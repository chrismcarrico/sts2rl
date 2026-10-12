//! Program options, game construction and the application state shared by the interactive
//! loop and the headless tests.

use std::path::PathBuf;

use ratatui::backend::TestBackend;
use ratatui::Terminal;
use sts2::core::dotnet::Rng;
use sts2::*;

use crate::ui::{Key, Request, UiState};

pub const USAGE: &str = "\
sts2-tui [--seed S] [--character ironclad|silent|defect|necrobinder|regent] [--ascension N]
         [--load FILE] [--save FILE] [--agent random [--delay MS]] [--hp N]
         [--sandbox ENCOUNTER|MONSTER [--deck CARDS] [--relics RELICS] [--potions POTIONS]]
         [--print WxH [--steps N] [--keys 'K ...']]

  --seed S        run seed (random if omitted; shown in the top bar)
  --sandbox X     fight one encounter (e.g. NibbitsWeak) or monster (e.g. BigDummy) outside a run
  --deck A,B+,..  sandbox deck by card name (+ for upgraded); likewise --relics and --potions
  --agent random  play automatically with uniformly random legal actions
  --delay MS      pause between agent actions (default 150)
  --hp N          debug: start with N HP and Max HP (lets the random agent get far)
  --load FILE     continue from a save file
  --save FILE     where S saves and L loads (default sts2-tui.save)
  --print WxH     no terminal: play --steps agent actions (default 0), press --keys, print one frame as text
  --keys 'K ...'  keys for --print: up down left right enter esc tab backtab pgup pgdn home end, or a character";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub seed: Option<String>,
    pub character: CharacterId,
    pub ascension: u8,
    pub load: Option<PathBuf>,
    pub save: PathBuf,
    pub sandbox: Option<String>,
    /// Sandbox deck (`Bash,Strike+`), relics and potions; `None` uses the character's own.
    pub deck: Option<String>,
    pub relics: Option<String>,
    pub potions: Option<String>,
    pub agent: bool,
    pub delay_ms: u64,
    /// Debug: the player's HP and Max HP at the start.
    pub hp: Option<i32>,
    pub print: Option<(u16, u16)>,
    pub steps: u64,
    pub keys: Vec<Key>,
    pub help: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            seed: None,
            character: CharacterId::Ironclad,
            ascension: 0,
            load: None,
            save: PathBuf::from("sts2-tui.save"),
            sandbox: None,
            deck: None,
            relics: None,
            potions: None,
            agent: false,
            delay_ms: 150,
            hp: None,
            print: None,
            steps: 0,
            keys: Vec::new(),
            help: false,
        }
    }
}

pub const CHARACTERS: [CharacterId; 5] = [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Defect, CharacterId::Necrobinder, CharacterId::Regent];

fn parse_character(s: &str) -> Result<CharacterId, String> {
    CHARACTERS.iter().copied().find(|c| c.name().eq_ignore_ascii_case(s)).ok_or_else(|| format!("unknown character '{s}' (ironclad, silent, defect, necrobinder, regent)"))
}

/// A key by name (`enter`, `left`, ...) or a single character.
pub fn parse_key(t: &str) -> Option<Key> {
    Some(match t.to_lowercase().as_str() {
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "enter" => Key::Enter,
        "esc" => Key::Esc,
        "tab" => Key::Tab,
        "backtab" => Key::BackTab,
        "pgup" => Key::PageUp,
        "pgdn" => Key::PageDown,
        "home" => Key::Home,
        "end" => Key::End,
        "space" => Key::Char(' '),
        _ => {
            let mut cs = t.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) => Key::Char(c),
                _ => return None,
            }
        }
    })
}

pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Options, String> {
    let mut o = Options::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--seed" => o.seed = Some(value("--seed")?),
            "--character" => o.character = parse_character(&value("--character")?)?,
            "--ascension" => {
                let v = value("--ascension")?;
                o.ascension = v.parse::<u8>().ok().filter(|n| *n <= 10).ok_or_else(|| format!("invalid ascension '{v}' (0-10)"))?;
            }
            "--load" => o.load = Some(PathBuf::from(value("--load")?)),
            "--save" => o.save = PathBuf::from(value("--save")?),
            "--sandbox" => o.sandbox = Some(value("--sandbox")?),
            "--deck" => o.deck = Some(value("--deck")?),
            "--relics" => o.relics = Some(value("--relics")?),
            "--potions" => o.potions = Some(value("--potions")?),
            "--agent" => {
                let v = value("--agent")?;
                if v != "random" {
                    return Err(format!("unknown agent '{v}' (random)"));
                }
                o.agent = true;
            }
            "--delay" => {
                let v = value("--delay")?;
                o.delay_ms = v.parse().map_err(|_| format!("invalid delay '{v}'"))?;
            }
            "--hp" => {
                let v = value("--hp")?;
                o.hp = Some(v.parse::<i32>().ok().filter(|n| *n > 0).ok_or_else(|| format!("invalid hp '{v}'"))?);
            }
            "--print" => {
                let v = value("--print")?;
                let (w, h) = v.split_once(['x', 'X']).ok_or_else(|| format!("invalid size '{v}' (WxH)"))?;
                o.print = Some((w.parse().map_err(|_| format!("invalid size '{v}'"))?, h.parse().map_err(|_| format!("invalid size '{v}'"))?));
            }
            "--steps" => {
                let v = value("--steps")?;
                o.steps = v.parse().map_err(|_| format!("invalid step count '{v}'"))?;
            }
            "--keys" => {
                let v = value("--keys")?;
                for t in v.split_whitespace() {
                    o.keys.push(parse_key(t).ok_or_else(|| format!("unknown key '{t}'"))?);
                }
            }
            "-h" | "--help" => o.help = true,
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    Ok(o)
}

/// A seed for players who did not pick one.
pub fn random_seed() -> String {
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let mut x = (nanos as u64) ^ ((std::process::id() as u64) << 32) ^ 0x9e37_79b9_7f4a_7c15;
    let mut s = String::new();
    for _ in 0..10 {
        // xorshift64
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.push(ALPHABET[(x % ALPHABET.len() as u64) as usize] as char);
    }
    s
}

fn sandbox_combat(name: &str) -> Result<SandboxCombat, String> {
    let want = norm(name);
    if let Some(e) = EncounterId::ALL.iter().copied().find(|e| norm(e.name()) == want) {
        return Ok(SandboxCombat::Encounter(e));
    }
    if let Some(m) = MonsterId::ALL.iter().copied().find(|m| norm(m.name()) == want) {
        return Ok(SandboxCombat::Monsters(vec![m]));
    }
    Err(format!("unknown encounter or monster '{name}' (e.g. NibbitsWeak, BigDummy)"))
}

fn norm(s: &str) -> String {
    s.replace(['_', '-', ' ', '\''], "").to_lowercase()
}

/// Looks `name` up among `all` by class name or English title, ignoring case and punctuation.
fn find_by_name<T: Copy>(all: &[T], name: &str, what: &str, names: impl Fn(T) -> [&'static str; 2]) -> Result<T, String> {
    let want = norm(name);
    all.iter().copied().find(|x| names(*x).iter().any(|n| norm(n) == want)).ok_or_else(|| format!("unknown {what} '{name}'"))
}

fn parse_list<T>(list: &Option<String>, f: impl Fn(&str) -> Result<T, String>) -> Result<Option<Vec<T>>, String> {
    match list {
        None => Ok(None),
        Some(s) => s.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()).map(&f).collect::<Result<Vec<T>, String>>().map(Some),
    }
}

/// Builds the simulator the options describe.
pub fn new_sim(o: &Options) -> Result<Sim, String> {
    sts2::init();
    if let Some(path) = &o.load {
        return Sim::load(path).map_err(|e| format!("cannot load {}: {e}", path.display()));
    }
    let seed = o.seed.clone().unwrap_or_else(random_seed);
    match &o.sandbox {
        Some(name) => {
            let combat = sandbox_combat(name)?;
            let mut spec = SandboxSpec::new(&seed, o.character);
            spec.ascension = o.ascension;
            spec.deck = parse_list(&o.deck, |t| {
                let (name, up) = match t.strip_suffix('+') {
                    Some(n) => (n, 1),
                    None => (t, 0),
                };
                find_by_name(&CardId::ALL, name, "card", |c| [c.name(), c.title()]).map(|c| (c, up.min(c.def().max_upgrade)))
            })?;
            spec.relics = parse_list(&o.relics, |t| find_by_name(&RelicId::ALL, t, "relic", |r| [r.name(), r.title()]))?;
            spec.potions = parse_list(&o.potions, |t| find_by_name(&PotionId::ALL, t, "potion", |p| [p.name(), p.title()]))?.unwrap_or_default();
            spec.max_hp = o.hp;
            let mut sim = Sim::sandbox(&spec);
            sim.start_combat(combat);
            Ok(sim)
        }
        None => {
            let mut sim = Sim::new_run(&seed, o.character, o.ascension);
            if let Some(hp) = o.hp {
                sim.debug_set_player_hp(hp);
            }
            Ok(sim)
        }
    }
}

pub struct App {
    pub sim: Sim,
    pub ui: UiState,
    pub save_path: PathBuf,
    pub quit: bool,
    rng: Rng,
}

impl App {
    pub fn new(mut sim: Sim, save_path: PathBuf) -> App {
        let ui = UiState::new(&mut sim);
        let rng = Rng::new(sim.g.seed ^ 0x5eed);
        App { sim, ui, save_path, quit: false, rng }
    }

    /// True while the game still has decisions to make.
    pub fn running(&self) -> bool {
        !self.ui.legal.is_empty()
    }

    /// Applies a legal action and refreshes the UI state.
    pub fn apply(&mut self, action: Action) {
        self.sim.step(action);
        self.ui.sync(&mut self.sim);
    }

    /// Feeds one key through the UI; applies the action it chose, and serves save/load/quit.
    pub fn on_key(&mut self, key: Key) {
        if let Some(a) = self.ui.handle_key(&self.sim, key) {
            self.apply(a);
        }
        match self.ui.request.take() {
            Some(Request::Quit) => self.quit = true,
            Some(Request::Save) => {
                self.ui.message = Some(match self.sim.save(&self.save_path) {
                    Ok(()) => format!("Game saved to {}", self.save_path.display()),
                    Err(e) => format!("Save failed: {e}"),
                });
            }
            Some(Request::Load) => match Sim::load(&self.save_path) {
                Ok(sim) => {
                    let agent = self.ui.agent;
                    self.sim = sim;
                    self.ui = UiState::new(&mut self.sim);
                    self.ui.agent = agent;
                    self.ui.message = Some(format!("Loaded {}", self.save_path.display()));
                }
                Err(e) => self.ui.message = Some(format!("Load failed: {e}")),
            },
            None => {}
        }
    }

    /// One uniformly random legal action. Returns false when nothing is left to do.
    pub fn agent_step(&mut self) -> bool {
        if self.ui.legal.is_empty() {
            return false;
        }
        let i = self.rng.next_int(self.ui.legal.len() as i32) as usize;
        let a = self.ui.legal[i];
        self.apply(a);
        true
    }

    /// Renders one frame into an off-screen terminal and returns it as text.
    pub fn frame_text(&self, width: u16, height: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(width, height)).expect("test backend");
        term.draw(|f| crate::render::draw(f, &self.sim, &self.ui)).expect("draw");
        buffer_text(term.backend().buffer())
    }
}

/// The characters of a rendered buffer, one line per row.
pub fn buffer_text(buf: &ratatui::buffer::Buffer) -> String {
    let area = buf.area;
    let mut out = String::new();
    for y in 0..area.height {
        let mut line = String::new();
        for x in 0..area.width {
            line.push_str(buf[(area.x + x, area.y + y)].symbol());
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}
