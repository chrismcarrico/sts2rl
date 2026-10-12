//! SmartFormat-style template expansion and BBCode-to-terminal styling.
//!
//! `expand` evaluates `{Var:formatter(options):format}` placeholders against a set of
//! variables (the semantics follow the game's `IFormatter` implementations and the
//! SmartFormat built-ins it uses: plural, conditional, choose); `rich` then turns the
//! resulting BBCode into styled segments. Nothing that reaches the screen contains raw
//! braces or tags.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

pub const ENERGY_ICON: &str = "◆";
pub const STAR_ICON: &str = "★";
const IMG_ENERGY: &str = "[img]energy_icon.png[/img]";
const IMG_STAR: &str = "[img]star_icon.png[/img]";

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    /// A number with the value it is compared against for `diff()` highlighting.
    Num { value: f64, base: f64 },
    Bool(bool),
    Str(String),
}

impl Val {
    pub fn int(v: i64) -> Val {
        Val::Num { value: v as f64, base: v as f64 }
    }
    pub fn num(v: f64) -> Val {
        Val::Num { value: v, base: v }
    }
}

/// Variables available to a template.
#[derive(Clone, Debug, Default)]
pub struct Vars {
    pub list: Vec<(String, Val)>,
    /// `IfUpgradedVar`'s display mode: `Some(true)` when the card is upgraded.
    pub upgraded: Option<bool>,
}

impl Vars {
    pub fn new() -> Vars {
        Vars::default()
    }
    pub fn set(&mut self, key: &str, v: Val) -> &mut Vars {
        match self.list.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = v,
            None => self.list.push((key.to_string(), v)),
        }
        self
    }
    pub fn with(mut self, key: &str, v: Val) -> Vars {
        self.set(key, v);
        self
    }
    pub fn int(self, key: &str, v: i64) -> Vars {
        self.with(key, Val::int(v))
    }
    pub fn flag(self, key: &str, v: bool) -> Vars {
        self.with(key, Val::Bool(v))
    }
    pub fn text(self, key: &str, v: impl Into<String>) -> Vars {
        self.with(key, Val::Str(v.into()))
    }
    pub fn get(&self, key: &str) -> Option<&Val> {
        self.list.iter().find(|(k, _)| k == key).or_else(|| self.list.iter().find(|(k, _)| k.eq_ignore_ascii_case(key))).map(|(_, v)| v)
    }
}

const FORMATTERS: [&str; 13] =
    ["diff", "inverseDiff", "energyIcons", "starIcons", "abs", "percentMore", "percentLess", "show", "plural", "cond", "choose", "n", "list"];

/// Text shown for a variable the caller did not supply.
const MISSING: &str = "?";

fn fmt_int(v: f64) -> String {
    let n = v.trunc() as i64;
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn plain(v: &Val) -> String {
    match v {
        Val::Num { value, .. } => {
            if value.fract() == 0.0 {
                fmt_int(*value)
            } else {
                format!("{value}")
            }
        }
        Val::Bool(b) => if *b { "True" } else { "False" }.to_string(),
        Val::Str(s) => s.clone(),
    }
}

/// Index of the `}` matching the `{` at `open`.
fn matching_brace(s: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &c) in s.iter().enumerate().skip(open) {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Splits on `sep` at brace depth 0.
fn split_top(s: &[char], sep: char) -> Vec<Vec<char>> {
    let mut out = vec![Vec::new()];
    let mut depth = 0i32;
    for &c in s {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            out.push(Vec::new());
        } else {
            out.last_mut().expect("non-empty").push(c);
        }
    }
    out
}

fn find_top(s: &[char], sep: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &c) in s.iter().enumerate() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if c == sep && depth == 0 {
            return Some(i);
        }
    }
    None
}

/// `name` or `name(options)` if `s` names a known formatter.
fn parse_formatter(s: &[char]) -> Option<(String, Option<String>)> {
    let text: String = s.iter().collect();
    let (name, opts) = match text.find('(') {
        Some(p) if text.ends_with(')') => (&text[..p], Some(text[p + 1..text.len() - 1].to_string())),
        Some(_) => return None,
        None => (text.as_str(), None),
    };
    FORMATTERS.contains(&name).then(|| (name.to_string(), opts))
}

fn english_plural(n: f64, count: usize) -> usize {
    let idx = match count {
        0 | 1 => 0,
        2 => usize::from(n != 1.0),
        3 => {
            if n == 0.0 {
                0
            } else if n == 1.0 {
                1
            } else {
                2
            }
        }
        _ => {
            if n < 0.0 {
                0
            } else if n == 0.0 {
                1
            } else if n == 1.0 {
                2
            } else {
                3
            }
        }
    };
    idx.min(count.saturating_sub(1))
}

/// Evaluates a SmartFormat condition prefix such as `>1`, `<=0`, `=2`, `>0&<5`, `=1/=2`.
fn eval_condition(cond: &str, n: f64) -> Option<bool> {
    let mut any = false;
    for alt in cond.split('/') {
        let mut all = true;
        for part in alt.split('&') {
            let part = part.trim();
            let (op, rest) = if let Some(r) = part.strip_prefix(">=") {
                (">=", r)
            } else if let Some(r) = part.strip_prefix("<=") {
                ("<=", r)
            } else if let Some(r) = part.strip_prefix("!=") {
                ("!=", r)
            } else if let Some(r) = part.strip_prefix('>') {
                (">", r)
            } else if let Some(r) = part.strip_prefix('<') {
                ("<", r)
            } else if let Some(r) = part.strip_prefix('=') {
                ("=", r)
            } else {
                return None;
            };
            let x: f64 = rest.trim().parse().ok()?;
            all &= match op {
                ">=" => n >= x,
                "<=" => n <= x,
                "!=" => n != x,
                ">" => n > x,
                "<" => n < x,
                _ => n == x,
            };
        }
        any |= all;
    }
    Some(any)
}

struct Expander<'a> {
    vars: &'a Vars,
}

thread_local! {
    /// While [`unresolved_in`] runs: the variables that were printed as [`MISSING`].
    static UNRESOLVED: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` and reports the variables its templates printed without having a value (shown as `?`).
pub fn unresolved_in<T>(f: impl FnOnce() -> T) -> (T, Vec<String>) {
    let before = UNRESOLVED.with(|u| u.borrow_mut().replace(Vec::new()));
    let out = f();
    let mut m = UNRESOLVED.with(|u| std::mem::replace(&mut *u.borrow_mut(), before)).unwrap_or_default();
    m.sort();
    m.dedup();
    (out, m)
}

impl Expander<'_> {
    fn miss(&self, name: &str, out: &mut String) {
        UNRESOLVED.with(|u| {
            if let Some(list) = u.borrow_mut().as_mut() {
                list.push(name.to_string());
            }
        });
        out.push_str(MISSING);
    }

    fn run(&self, tpl: &[char], current: Option<&Val>, out: &mut String) {
        let mut i = 0;
        while i < tpl.len() {
            let c = tpl[i];
            if c == '{' {
                match matching_brace(tpl, i) {
                    Some(end) => {
                        self.placeholder(&tpl[i + 1..end], current, out);
                        i = end + 1;
                    }
                    None => i += 1, // unbalanced: drop the brace
                }
            } else {
                if c != '}' {
                    out.push(c);
                }
                i += 1;
            }
        }
    }

    fn sub(&self, tpl: &[char], current: Option<&Val>) -> String {
        let mut s = String::new();
        self.run(tpl, current, &mut s);
        s
    }

    fn placeholder(&self, inner: &[char], current: Option<&Val>, out: &mut String) {
        let (sel, rest) = match find_top(inner, ':') {
            Some(p) => (&inner[..p], Some(&inner[p + 1..])),
            None => (inner, None),
        };
        let sel: String = sel.iter().collect::<String>().trim().to_string();
        // `Name.StringValue` and similar member accesses resolve to the variable itself.
        let name = sel.split('.').next().unwrap_or("");
        let is_upgrade_var = name == "IfUpgraded";
        let val: Option<&Val> = if name.is_empty() { current } else { self.vars.get(name) };

        let (formatter, opts, format): (Option<String>, Option<String>, Option<&[char]>) = match rest {
            None => (None, None, None),
            Some(rest) => {
                let (head, tail) = match find_top(rest, ':') {
                    Some(p) => (&rest[..p], Some(&rest[p + 1..])),
                    None => (rest, None),
                };
                match parse_formatter(head) {
                    Some((n, o)) => (Some(n), o, tail),
                    None => (None, None, Some(rest)),
                }
            }
        };
        let num = match val {
            Some(Val::Num { value, .. }) => Some(*value),
            Some(Val::Bool(b)) => Some(if *b { 1.0 } else { 0.0 }),
            Some(Val::Str(s)) => s.trim().parse::<f64>().ok(),
            None => None,
        };
        let options = || -> Vec<Vec<char>> { format.map(|f| split_top(f, '|')).unwrap_or_default() };
        let pick_bool = |b: bool, o: &[Vec<char>]| -> Option<usize> {
            if o.is_empty() {
                None
            } else if b {
                Some(0)
            } else if o.len() > 1 {
                Some(1)
            } else {
                None
            }
        };

        match formatter.as_deref() {
            Some("diff") | Some("inverseDiff") => match val {
                Some(Val::Num { value, base }) => {
                    let (v, b) = (value.trunc() as i64, base.trunc() as i64);
                    let cmp = if formatter.as_deref() == Some("diff") { v.cmp(&b) } else { b.cmp(&v) };
                    match cmp {
                        std::cmp::Ordering::Greater => out.push_str(&format!("[green]{v}[/green]")),
                        std::cmp::Ordering::Less => out.push_str(&format!("[red]{v}[/red]")),
                        std::cmp::Ordering::Equal => out.push_str(&v.to_string()),
                    }
                }
                Some(v) => out.push_str(&plain(v)),
                None => self.miss(name, out),
            },
            Some("energyIcons") => {
                let count = match val {
                    Some(Val::Num { value, .. }) => Some(value.trunc() as i64),
                    // A colour prefix string: the count comes from the options.
                    _ => opts.as_deref().and_then(|o| o.trim().parse::<i64>().ok()),
                };
                match count {
                    Some(n) if (1..4).contains(&n) => out.push_str(&IMG_ENERGY.repeat(n as usize)),
                    Some(n) => out.push_str(&format!("{n}{IMG_ENERGY}")),
                    None => {
                        self.miss(name, out);
                        out.push_str(IMG_ENERGY);
                    }
                }
            }
            Some("starIcons") => match num {
                Some(n) if n >= 1.0 => out.push_str(&IMG_STAR.repeat((n as usize).min(20))),
                Some(_) => {}
                None => {
                    self.miss(name, out);
                    out.push_str(IMG_STAR);
                }
            },
            Some("abs") => match num {
                Some(n) => out.push_str(&plain(&Val::num(n.abs()))),
                None => self.miss(name, out),
            },
            Some("percentMore") => match num {
                Some(n) => out.push_str(&(((n - 1.0) * 100.0).round() as i64).to_string()),
                None => self.miss(name, out),
            },
            Some("percentLess") => match num {
                Some(n) => out.push_str(&(((1.0 - n) * 100.0).round() as i64).to_string()),
                None => self.miss(name, out),
            },
            Some("n") => match num {
                Some(n) => out.push_str(&fmt_int(n)),
                None => self.miss(name, out),
            },
            Some("list") => {}
            Some("show") => {
                let o = options();
                let upgraded = self.vars.upgraded.unwrap_or(false);
                if let Some(i) = pick_bool(upgraded, &o) {
                    self.run(&o[i], val, out);
                }
            }
            Some("plural") => {
                let o = options();
                if !o.is_empty() {
                    let i = match num {
                        Some(n) => english_plural(n, o.len()),
                        None => o.len() - 1,
                    };
                    self.run(&o[i], val, out);
                }
            }
            Some("cond") => {
                let o = options();
                self.conditional(&o, val, num, out);
            }
            Some("choose") => {
                let o = options();
                let keys: Vec<&str> = opts.as_deref().unwrap_or("").split('|').collect();
                let needle = match val {
                    Some(Val::Bool(b)) => Some(if *b { "true".to_string() } else { "false".to_string() }),
                    Some(v) => Some(plain(v)),
                    None => None,
                };
                let hit = needle.and_then(|n| keys.iter().position(|k| k.eq_ignore_ascii_case(&n)));
                match hit {
                    Some(i) if i < o.len() => self.run(&o[i], val, out),
                    // No match: the extra trailing option is the default.
                    _ if o.len() > keys.len() => self.run(&o[o.len() - 1], val, out),
                    _ => {}
                }
            }
            Some(_) => {}
            None => match format {
                None => match val {
                    Some(v) => out.push_str(&plain(v)),
                    None if is_upgrade_var => {}
                    None => self.miss(name, out),
                },
                Some(_) => {
                    let o = options();
                    if is_upgrade_var {
                        if let Some(i) = pick_bool(self.vars.upgraded.unwrap_or(false), &o) {
                            self.run(&o[i], val, out);
                        }
                        return;
                    }
                    match val {
                        Some(Val::Bool(b)) => {
                            if let Some(i) = pick_bool(*b, &o) {
                                self.run(&o[i], val, out);
                            }
                        }
                        Some(Val::Num { value, .. }) => {
                            if o.len() > 1 {
                                self.run(&o[english_plural(*value, o.len())], val, out);
                            } else {
                                out.push_str(&plain(val.expect("some")));
                            }
                        }
                        Some(Val::Str(s)) => {
                            // A string is "truthy" when non-empty.
                            if let Some(i) = pick_bool(!s.is_empty(), &o) {
                                self.run(&o[i], val, out);
                            }
                        }
                        // Unknown flags read as false / "other".
                        None => {
                            if o.len() > 1 {
                                self.run(&o[o.len() - 1], None, out);
                            }
                        }
                    }
                }
            },
        }
    }

    fn conditional(&self, o: &[Vec<char>], val: Option<&Val>, num: Option<f64>, out: &mut String) {
        if o.is_empty() {
            return;
        }
        let mut had_condition = false;
        for opt in o {
            let cond_end = opt.iter().position(|c| *c == '?');
            let parsed = cond_end.and_then(|p| {
                let cond: String = opt[..p].iter().collect();
                eval_condition(&cond, num.unwrap_or(0.0)).map(|ok| (ok, p))
            });
            match parsed {
                Some((ok, p)) => {
                    had_condition = true;
                    if ok && num.is_some() {
                        self.run(&opt[p + 1..], val, out);
                        return;
                    }
                }
                None => {
                    if had_condition {
                        // The else branch.
                        self.run(opt, val, out);
                        return;
                    }
                }
            }
        }
        if had_condition {
            return;
        }
        let i = match val {
            Some(Val::Bool(b)) => usize::from(!*b),
            Some(Val::Num { value, .. }) => english_plural(*value, o.len()),
            Some(Val::Str(s)) => usize::from(s.is_empty()),
            None => o.len() - 1,
        };
        if i < o.len() {
            self.run(&o[i], val, out);
        }
    }
}

/// Expands every placeholder of `tpl`; the result may still contain BBCode.
pub fn expand(tpl: &str, vars: &Vars) -> String {
    let chars: Vec<char> = tpl.chars().collect();
    Expander { vars }.sub(&chars, None)
}


// ------------------------------------------------------------------ BBCode

pub type Seg = (String, Style);

fn tag_style(tag: &str, base: Style) -> Option<Style> {
    Some(match tag {
        "gold" => base.fg(Color::Yellow),
        "blue" => base.fg(Color::LightBlue),
        "red" => base.fg(Color::LightRed),
        "green" => base.fg(Color::LightGreen),
        "purple" => base.fg(Color::Magenta),
        "orange" => base.fg(Color::Indexed(208)),
        "aqua" => base.fg(Color::Cyan),
        "pink" => base.fg(Color::LightMagenta),
        "b" => base.add_modifier(Modifier::BOLD),
        "i" | "sine" | "jitter" | "shake" | "thinky_dots" | "rainbow" => base.add_modifier(Modifier::ITALIC),
        _ => return None,
    })
}

fn is_tag_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic() || c == '_')
}

/// Parses BBCode into styled segments. Unknown tags are dropped; images become icons.
pub fn rich(text: &str, base: Style) -> Vec<Seg> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<Seg> = Vec::new();
    let mut stack: Vec<(String, Style)> = Vec::new();
    let mut style = base;
    let mut buf = String::new();
    let mut i = 0;
    let flush = |buf: &mut String, style: Style, out: &mut Vec<Seg>| {
        if !buf.is_empty() {
            out.push((std::mem::take(buf), style));
        }
    };
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(len) = chars[i + 1..].iter().position(|c| *c == ']' || *c == '[' || *c == '\n').filter(|p| chars[i + 1 + p] == ']') {
                let body: String = chars[i + 1..i + 1 + len].iter().collect();
                let closing = body.starts_with('/');
                let name = body.trim_start_matches('/').split(['=', ' ']).next().unwrap_or("").to_string();
                if is_tag_name(&name) {
                    let after = i + len + 2;
                    if name == "lb" || name == "rb" {
                        buf.push(if name == "lb" { '(' } else { ')' });
                        i = after;
                        continue;
                    }
                    if name == "img" && !closing {
                        // `[img]path[/img]`
                        let rest: String = chars[after..].iter().collect();
                        let (path, skip) = match rest.find("[/img]") {
                            Some(p) => (rest[..p].to_string(), rest[..p].chars().count() + 6),
                            None => (String::new(), 0),
                        };
                        flush(&mut buf, style, &mut out);
                        if path.contains("star") {
                            out.push((STAR_ICON.to_string(), style.fg(Color::LightYellow)));
                        } else if path.contains("energy") {
                            out.push((ENERGY_ICON.to_string(), style.fg(Color::Indexed(208))));
                        } else {
                            out.push(("*".to_string(), style));
                        }
                        i = after + skip;
                        continue;
                    }
                    flush(&mut buf, style, &mut out);
                    if closing {
                        if let Some(p) = stack.iter().rposition(|(n, _)| *n == name) {
                            style = stack[p].1;
                            stack.truncate(p);
                        }
                    } else {
                        stack.push((name.clone(), style));
                        if let Some(s) = tag_style(&name, style) {
                            style = s;
                        }
                    }
                    i = after;
                    continue;
                }
            }
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut buf, style, &mut out);
    out
}

/// Expand + style in one step.
pub fn format(tpl: &str, vars: &Vars, base: Style) -> Vec<Seg> {
    rich(&expand(tpl, vars), base)
}

/// The text of `segs` without styling.
pub fn plain_text(segs: &[Seg]) -> String {
    segs.iter().map(|(s, _)| s.as_str()).collect()
}

/// Expand to unstyled text (newlines kept).
pub fn format_plain(tpl: &str, vars: &Vars) -> String {
    plain_text(&format(tpl, vars, Style::default()))
}

/// True if `s` still contains a template brace or a BBCode-looking tag.
pub fn has_markup(s: &str) -> bool {
    if s.contains('{') || s.contains('}') {
        return true;
    }
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(len) = chars[i + 1..].iter().position(|c| *c == ']') {
                let body: String = chars[i + 1..i + 1 + len].iter().collect();
                let name = body.trim_start_matches('/').split(['=', ' ']).next().unwrap_or("");
                if is_tag_name(name) {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// Terminal cell width of a character (a small approximation of East Asian Width).
pub fn char_width(c: char) -> usize {
    let u = c as u32;
    if u < 0x20 || (0x300..=0x36f).contains(&u) || (0x200b..=0x200f).contains(&u) || (0xfe00..=0xfe0f).contains(&u) {
        0
    } else if (0x1100..=0x115f).contains(&u)
        || (0x2e80..=0xa4cf).contains(&u)
        || (0xac00..=0xd7a3).contains(&u)
        || (0xf900..=0xfaff).contains(&u)
        || (0xfe30..=0xfe4f).contains(&u)
        || (0xff00..=0xff60).contains(&u)
        || (0xffe0..=0xffe6).contains(&u)
        || (0x1f300..=0x1faff).contains(&u)
        || (0x20000..=0x3fffd).contains(&u)
    {
        2
    } else {
        1
    }
}

pub fn text_width(s: &str) -> usize {
    s.chars().map(char_width).sum()
}

/// Word-wraps styled segments to `width` columns. Newlines in the text start a new line.
pub fn wrap(segs: &[Seg], width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    // Tokenize into (text, style, is_space) words; "\n" is a hard break.
    let mut lines: Vec<Vec<Span<'static>>> = vec![Vec::new()];
    let mut col = 0usize;
    let mut word: Vec<(String, Style)> = Vec::new();
    let mut word_w = 0usize;

    fn push(lines: &mut [Vec<Span<'static>>], text: String, style: Style) {
        let line = lines.last_mut().expect("non-empty");
        match line.last_mut() {
            Some(last) if last.style == style => last.content.to_mut().push_str(&text),
            _ => line.push(Span::styled(text, style)),
        }
    }
    let flush_word = |lines: &mut Vec<Vec<Span<'static>>>, col: &mut usize, word: &mut Vec<(String, Style)>, word_w: &mut usize| {
        if word.is_empty() {
            return;
        }
        if *col + *word_w > width && *col > 0 {
            // Drop the trailing space of the wrapped line.
            if let Some(last) = lines.last_mut().and_then(|l| l.last_mut()) {
                let t = last.content.trim_end().to_string();
                last.content = t.into();
            }
            lines.push(Vec::new());
            *col = 0;
        }
        for (text, style) in word.drain(..) {
            // Break words longer than a whole line.
            let mut piece = String::new();
            for ch in text.chars() {
                let w = char_width(ch);
                if *col + w > width && *col > 0 {
                    push(lines, std::mem::take(&mut piece), style);
                    lines.push(Vec::new());
                    *col = 0;
                }
                piece.push(ch);
                *col += w;
            }
            if !piece.is_empty() {
                push(lines, piece, style);
            }
        }
        *word_w = 0;
    };

    for (text, style) in segs {
        for ch in text.chars() {
            match ch {
                '\n' => {
                    flush_word(&mut lines, &mut col, &mut word, &mut word_w);
                    lines.push(Vec::new());
                    col = 0;
                }
                ' ' => {
                    flush_word(&mut lines, &mut col, &mut word, &mut word_w);
                    if col > 0 && col < width {
                        push(&mut lines, " ".to_string(), *style);
                        col += 1;
                    }
                }
                '\r' | '\t' => {}
                _ => {
                    match word.last_mut() {
                        Some((t, s)) if s == style => t.push(ch),
                        _ => word.push((ch.to_string(), *style)),
                    }
                    word_w += char_width(ch);
                }
            }
        }
    }
    flush_word(&mut lines, &mut col, &mut word, &mut word_w);
    lines.into_iter().map(Line::from).collect()
}

/// A single line (newlines become spaces), truncated by the widget that draws it.
pub fn one_line(segs: &[Seg]) -> Line<'static> {
    Line::from(segs.iter().map(|(t, s)| Span::styled(t.replace('\n', " "), *s)).collect::<Vec<_>>())
}
