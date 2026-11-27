//! Drawing. `draw` is a pure function of the simulator and the UI state.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Widget};
use ratatui::Frame;
use sts2::core::exec::{Board, BoardCell, BoardTool, SelectKind};
use sts2::core::map::{MapCoord, MapPointType};
use sts2::core::view;
use sts2::*;

use crate::detail::{self, bold, dim};
use crate::fmt::{self, ENERGY_ICON, STAR_ICON};
use crate::loc;
use crate::model::{Act, Region, RegionKind, ScreenKind, Thing};
use crate::text;
use crate::ui::{popup_things, Mode, Popup, PopupKind, UiState};

fn accent() -> Style {
    Style::default().fg(Color::Yellow)
}

fn block(title: &str, focused: bool) -> Block<'static> {
    let st = if focused { Style::default().fg(Color::Yellow) } else { Style::default().fg(Color::DarkGray) };
    Block::bordered().border_style(st).title(Span::styled(format!(" {title} "), if focused { st.add_modifier(Modifier::BOLD) } else { Style::default().fg(Color::Gray) }))
}

fn inner(area: Rect) -> Rect {
    Rect { x: area.x + 1, y: area.y + 1, width: area.width.saturating_sub(2), height: area.height.saturating_sub(2) }
}

fn lines(buf: &mut Buffer, area: Rect, lines: Vec<Line<'static>>) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    Paragraph::new(lines).render(area, buf);
}

fn boxed(buf: &mut Buffer, area: Rect, title: &str, focused: bool, content: Vec<Line<'static>>) {
    if area.width < 2 || area.height < 2 {
        lines(buf, area, content);
        return;
    }
    block(title, focused).render(area, buf);
    lines(buf, inner(area), content);
}

/// Splits `area` into a top part of `h` rows and the rest.
fn split_top(area: Rect, h: u16) -> (Rect, Rect) {
    let h = h.min(area.height);
    (Rect { height: h, ..area }, Rect { y: area.y + h, height: area.height - h, ..area })
}
fn split_bottom(area: Rect, h: u16) -> (Rect, Rect) {
    let h = h.min(area.height);
    (Rect { height: area.height - h, ..area }, Rect { y: area.y + area.height - h, height: h, ..area })
}
fn split_left(area: Rect, w: u16) -> (Rect, Rect) {
    let w = w.min(area.width);
    (Rect { width: w, ..area }, Rect { x: area.x + w, width: area.width - w, ..area })
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 2, width: w, height: h }
}

/// First visible row so that `cursor` stays inside a window of `height` rows.
fn scroll_for(cursor: usize, len: usize, height: usize) -> usize {
    if height == 0 || len <= height {
        return 0;
    }
    cursor.saturating_sub(height / 2).min(len - height)
}

fn highlight(mut line: Line<'static>, on: bool) -> Line<'static> {
    if on {
        for s in line.spans.iter_mut() {
            s.style = s.style.add_modifier(Modifier::REVERSED);
        }
    }
    line
}

fn prefix(line: Line<'static>, p: Vec<Span<'static>>) -> Line<'static> {
    let mut spans = p;
    spans.extend(line.spans);
    Line::from(spans)
}

// ------------------------------------------------------------------ top bar and hints

/// The fields of the top bar in display order, each with how soon it is given up when the bar
/// does not fit (0 = never, higher = dropped earlier).
fn top_bar_fields(sim: &Sim, ui: &UiState, wide: bool) -> Vec<(u8, Vec<Span<'static>>)> {
    let g = &sim.g;
    let p = &g.creatures[0];
    let name = text::character_name(g.players[0].character);
    let mut potions = vec![Span::raw(if wide { "Potions " } else { "Pot " })];
    for slot in &g.players[0].potions {
        potions.push(match slot {
            Some(_) => Span::styled("●", Style::default().fg(Color::LightCyan)),
            None => Span::styled("○", dim()),
        });
    }
    let mut f: Vec<(u8, Vec<Span<'static>>)> = vec![
        (0, vec![Span::styled(if wide { name } else { name.trim_start_matches("The ").to_string() }, bold().fg(Color::LightCyan))]),
        (0, vec![Span::styled(format!("HP {}/{}", p.hp, p.max_hp), Style::default().fg(Color::LightRed))]),
        (0, vec![Span::styled(format!("{} {}", if wide { "Gold" } else { "G" }, g.players[0].gold), accent())]),
        (5, potions),
        (7, vec![Span::raw(format!("{} {}", if wide { "Relics" } else { "Rel" }, g.players[0].relics.len()))]),
    ];
    match g.run.as_deref() {
        Some(run) => {
            let act = run.acts.get(g.act_index as usize).map(|a| text::act_name(a.id)).unwrap_or_default();
            f.push((2, vec![Span::raw(if wide { format!("Act {} {act}", g.act_index + 1) } else { format!("Act {}", g.act_index + 1) })]));
            f.push((1, vec![Span::raw(format!("Floor {}", g.total_floor))]));
        }
        None => f.push((2, vec![Span::raw("Sandbox")])),
    }
    f.push((6, vec![Span::raw(format!("A{}", g.ascension))]));
    f.push((3, vec![Span::styled(format!("Seed {}", g.seed_string), dim())]));
    if ui.agent {
        f.push((4, vec![Span::styled("AGENT", Style::default().fg(Color::LightMagenta))]));
    }
    f
}

fn top_bar(sim: &Sim, ui: &UiState, width: u16) -> Line<'static> {
    let spans_w = |spans: &[Span<'static>]| spans.iter().map(|s| fmt::text_width(&s.content)).sum::<usize>();
    // The long form where it fits, else the short one, giving up the least important fields
    // until the rest fits: nothing is ever cut off at the right edge.
    for wide in [true, false] {
        let sep_w = if wide { 3 } else { 2 };
        let mut fields = top_bar_fields(sim, ui, wide);
        loop {
            let total = fields.iter().map(|(_, s)| spans_w(s)).sum::<usize>() + sep_w * fields.len().saturating_sub(1);
            if total <= width as usize {
                let mut out: Vec<Span<'static>> = Vec::new();
                for (i, (_, spans)) in fields.into_iter().enumerate() {
                    if i > 0 {
                        out.push(Span::styled(if wide { " | " } else { "  " }, dim()));
                    }
                    out.extend(spans);
                }
                return Line::from(out);
            }
            if wide {
                break;
            }
            let Some(drop) = fields.iter().enumerate().filter(|(_, (p, _))| *p > 0).max_by_key(|(_, (p, _))| *p).map(|(i, _)| i) else {
                return Line::from(fields.into_iter().flat_map(|(_, s)| s.into_iter().chain([Span::raw("  ")])).collect::<Vec<_>>());
            };
            fields.remove(drop);
        }
    }
    Line::default()
}

/// `text` (items separated by two spaces) without the trailing items that do not fit in `width`.
fn fit_hint(text: &str, width: u16) -> String {
    let mut out = String::new();
    for item in text.split("  ").filter(|i| !i.is_empty()) {
        let item = item.trim();
        let add = if out.is_empty() { fmt::text_width(item) } else { fmt::text_width(item) + 2 };
        if fmt::text_width(&out) + add > width as usize {
            break;
        }
        if !out.is_empty() {
            out.push_str("  ");
        }
        out.push_str(item);
    }
    out
}

fn hint_line(ui: &UiState, width: u16) -> Line<'static> {
    if let Some(m) = &ui.message {
        return Line::from(Span::styled(m.clone(), Style::default().fg(Color::LightYellow)));
    }
    // The long form where it fits whole, else the short one (trimmed to whole items).
    let long = hint_text(ui, true);
    let text = if fmt::text_width(long) <= width as usize { long } else { hint_text(ui, false) };
    Line::from(Span::styled(fit_hint(text, width), dim()))
}

/// The key hints of the current screen, long or short form (items separated by two spaces).
pub fn hint_text(ui: &UiState, wide: bool) -> &'static str {
    if let Some(p) = ui.nav.popups.last() {
        match p.kind {
            PopupKind::ConfirmQuit => "y/enter: quit  any other key: stay",
            PopupKind::Deck | PopupKind::Relics | PopupKind::Potions | PopupKind::Pile(_) => "up/down: move  enter/i: details  esc: close",
            _ => "up/down: scroll  esc: close",
        }
    } else {
        match (&ui.nav.mode, ui.screen.kind, wide) {
            (Mode::Target { .. }, _, _) => "TARGET  left/right: choose  enter: confirm  1-9: pick  esc: cancel",
            (Mode::Menu { .. }, _, _) => "up/down: choose  enter: confirm  esc: cancel",
            (_, ScreenKind::Combat, true) => "? help  arrows/hjkl move  enter play  1-0 card  e end turn  tab region  p potions  w/g/x piles  d deck  r relics  i info  q quit",
            (_, ScreenKind::Combat, false) => "? help  1-0/enter play  e end turn  tab region  i info  p potions  d deck",
            (_, ScreenKind::Map, _) => "? help  left/right choose  enter travel  p potions  d deck  r relics  q quit  i info",
            (_, ScreenKind::Choice(_), _) if ui.screen.region(RegionKind::Grid).is_some() => "? help  arrows move  enter divine  t switch tool  tab buttons  i info  d deck  r relics",
            (_, ScreenKind::Choice(_), true) => "? help  up/down move  enter choose  1-0 pick  c confirm  n skip/leave/proceed  tab buttons  p potions  i info  d deck  r relics  m map",
            (_, ScreenKind::Choice(_), false) => "? help  enter/1-0 choose  c confirm  n skip/leave  i info  d deck  m map",
            (_, ScreenKind::Over { .. }, _) => "d deck  r relics  o log  S save  L load  q quit",
        }
    }
}

// ------------------------------------------------------------------ map

fn map_lines(sim: &Sim, ui: &UiState, area: Rect, interactive: bool, scroll: isize) -> Vec<Line<'static>> {
    let g = &sim.g;
    let Some(run) = g.run.as_deref() else { return vec![Line::from("No map.")] };
    let Some(m) = run.map.as_ref() else { return vec![Line::from("No map.")] };
    let top_row = m.points.iter().map(|p| p.coord.row).max().unwrap_or(0);
    let cell = ((area.width as usize).saturating_sub(4) / m.cols.max(1)).clamp(4, 8);
    let width = m.cols * cell + 2;
    let two_line = true;
    let per_row = if two_line { 2 } else { 1 };
    let total = (top_row as usize + 1) * per_row;
    let mut grid: Vec<Vec<(char, Style)>> = vec![vec![(' ', Style::default()); width]; total];
    let x_of = |col: i32| -> usize { (col.max(0) as usize) * cell + 2 };
    let y_of = |row: i32| -> usize { (top_row - row) as usize * per_row };
    let current = run.visited.last().copied();
    let travel: Vec<MapCoord> = if interactive {
        ui.screen.regions.iter().filter(|r| r.kind == RegionKind::MapNodes).flat_map(|r| &r.entries).filter_map(|e| if let Thing::MapNode(c) = e.thing { Some(c) } else { None }).collect()
    } else {
        sts2::core::run::travelable_coords(g)
    };
    let focused = if interactive && ui.nav.popups.is_empty() {
        ui.nav.entry(&ui.screen).and_then(|e| if let Thing::MapNode(c) = e.thing { Some(c) } else { None })
    } else {
        None
    };
    let visited = |c: MapCoord| run.visited.contains(&c);
    for (pi, p) in m.points.iter().enumerate() {
        // Points the generator pruned stay in the list but are no longer on the map.
        if m.get_point(p.coord.col, p.coord.row) != Some(pi as sts2::core::map::PointId) {
            continue;
        }
        let (x, y) = (x_of(p.coord.col), y_of(p.coord.row));
        // Edges to children (the row above on screen).
        if two_line && y > 0 {
            for ch in p.children.iter() {
                let cc = m.p(*ch).coord;
                let cx = x_of(cc.col);
                let on_path = visited(p.coord) && visited(cc);
                let st = if on_path { Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD) } else { dim() };
                let (ex, chr) = match cx.cmp(&x) {
                    std::cmp::Ordering::Equal => (x, '|'),
                    std::cmp::Ordering::Greater => ((x + cx) / 2, '/'),
                    std::cmp::Ordering::Less => ((x + cx) / 2, '\\'),
                };
                if let Some(cell) = grid.get_mut(y - 1).and_then(|r| r.get_mut(ex)) {
                    if cell.0 == ' ' || on_path {
                        *cell = (chr, st);
                    }
                }
            }
        }
        let (glyph, color) = text::map_point_glyph(g, p.coord, p.ty);
        let mut st = Style::default().fg(color);
        if visited(p.coord) {
            st = Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD);
        }
        if Some(p.coord) == current {
            st = Style::default().fg(Color::Black).bg(Color::LightGreen).add_modifier(Modifier::BOLD);
        }
        if travel.contains(&p.coord) {
            st = Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD);
        }
        if Some(p.coord) == focused {
            st = Style::default().fg(Color::Black).bg(Color::Yellow).add_modifier(Modifier::BOLD);
            if x >= 1 {
                grid[y][x - 1] = ('[', accent());
            }
            if x + 1 < width {
                grid[y][x + 1] = (']', accent());
            }
        }
        if let Some(cell) = grid.get_mut(y).and_then(|r| r.get_mut(x)) {
            *cell = (glyph, st);
        }
    }
    // Keep the row of interest in view.
    let focus_row = focused.map(|c| c.row).or(current.map(|c| c.row + 1)).unwrap_or(0).min(top_row);
    let h = area.height as usize;
    let start = (scroll_for(y_of(focus_row), total, h) as isize + scroll).clamp(0, total.saturating_sub(h) as isize) as usize;
    grid.into_iter()
        .skip(start)
        .take(h)
        .map(|row| {
            let mut spans: Vec<Span<'static>> = Vec::new();
            for (c, st) in row {
                match spans.last_mut() {
                    Some(last) if last.style == st => last.content.to_mut().push(c),
                    _ => spans.push(Span::styled(c.to_string(), st)),
                }
            }
            Line::from(spans)
        })
        .collect()
}

fn legend_lines(sim: &Sim) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    for t in [
        MapPointType::Unknown,
        MapPointType::Shop,
        MapPointType::Treasure,
        MapPointType::RestSite,
        MapPointType::Monster,
        MapPointType::Elite,
        MapPointType::Boss,
        MapPointType::Ancient,
    ] {
        let (g, c) = text::point_glyph(t);
        out.push(Line::from(vec![Span::styled(format!(" {g} "), Style::default().fg(c).add_modifier(Modifier::BOLD)), Span::raw(text::point_type_name(t))]));
    }
    out.push(Line::default());
    out.push(Line::from(vec![Span::styled(" M ", Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)), Span::raw("visited")]));
    out.push(Line::from(vec![Span::styled(" M ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)), Span::raw("reachable")]));
    out.push(Line::from(Span::styled(" A visited ? shows what it was", dim())));
    if let Some(run) = sim.g.run.as_deref() {
        if let Some(b) = run.acts.get(sim.g.act_index as usize).and_then(|a| a.boss) {
            out.push(Line::default());
            out.push(Line::from(vec![Span::styled("Boss: ", dim()), Span::styled(text::encounter_name(b), Style::default().fg(Color::LightRed))]));
        }
    }
    out
}

fn draw_map(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState, interactive: bool, scroll: isize) {
    let side_w = if area.width >= 70 { 34 } else { 0 };
    let (main, side) = split_left(area, area.width - side_w);
    let title = if interactive && sim.g.run.as_deref().is_some_and(|r| r.visited.is_empty()) { loc::raw("map", "STARTING_ROOM_PROMPT") } else { "Map" };
    block(title, interactive).render(main, buf);
    let ia = inner(main);
    lines(buf, ia, map_lines(sim, ui, ia, interactive, scroll));
    if side_w > 0 {
        let mut l = legend_lines(sim);
        if interactive {
            if let Some(e) = ui.nav.entry(&ui.screen) {
                l.push(Line::default());
                l.extend(detail::thing_detail(sim, &e.thing, None, side_w as usize - 2));
            }
        }
        boxed(buf, side, loc::raw("map", "LEGEND_HEADER"), false, l);
    }
}

// ------------------------------------------------------------------ combat

fn creature_line(sim: &Sim, c: CreatureId, marker: Span<'static>, name_style: Style, bar_w: usize) -> Line<'static> {
    let g = &sim.g;
    let cr = g.creature(c);
    let mut s = vec![marker, Span::styled(format!("{:<18.18}", text::creature_name(g, c)), name_style), Span::raw(" ")];
    s.extend(detail::hp_bar(cr, bar_w));
    s.push(Span::raw(format!(" {:<7}", detail::hp_text(cr))));
    if cr.block > 0 {
        s.push(Span::styled(format!(" Block {}", cr.block), Style::default().fg(Color::LightBlue)));
    }
    let intents = detail::intent_spans(g, c);
    if !intents.is_empty() && cr.side == CombatSide::Enemy {
        s.push(Span::styled("  > ", dim()));
        s.extend(intents);
    }
    let powers = detail::power_spans(g, c);
    if !powers.is_empty() {
        s.push(Span::raw("  "));
        s.extend(powers);
    }
    Line::from(s)
}

fn region_focus(ui: &UiState, kind: RegionKind) -> Option<usize> {
    if !ui.nav.popups.is_empty() {
        return None;
    }
    let (i, _) = ui.screen.region(kind)?;
    (ui.nav.region == i).then(|| ui.nav.cursor())
}

fn draw_enemies(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState) {
    let g = &sim.g;
    let cb = g.combat();
    let aimed = ui.nav.aimed(&ui.screen);
    let focus = region_focus(ui, RegionKind::Enemies);
    let enemies: Vec<CreatureId> = cb.enemies.iter().copied().filter(|e| g.is_alive(*e)).collect();
    let bar_w = if area.width >= 100 { 16 } else { 10 };
    let mut out = Vec::new();
    for (i, &e) in enemies.iter().enumerate() {
        let is_aimed = aimed == Some(e);
        let marker = if is_aimed { Span::styled(">> ", Style::default().fg(Color::LightRed).add_modifier(Modifier::BOLD)) } else { Span::styled(format!("{:>2} ", i + 1), dim()) };
        let mut st = bold();
        if is_aimed {
            st = st.fg(Color::LightRed).add_modifier(Modifier::REVERSED);
        } else if focus == Some(i) {
            st = st.add_modifier(Modifier::REVERSED);
        }
        out.push(creature_line(sim, e, marker, st, bar_w));
    }
    if enemies.is_empty() {
        out.push(Line::from(Span::styled("No enemies.", dim())));
    }
    let h = inner(area).height as usize;
    let start = scroll_for(focus.or(aimed.and_then(|a| enemies.iter().position(|e| *e == a))).unwrap_or(0), out.len(), h);
    let title = match cb.encounter {
        Some(e) => format!("Enemies - {}", text::encounter_name(e)),
        None => "Enemies".to_string(),
    };
    boxed(buf, area, &title, focus.is_some() || aimed.is_some(), out.into_iter().skip(start).collect());
}

fn orb_line(g: &Game) -> Option<Line<'static>> {
    let cb = g.combat();
    if cb.pcs[0].orb_capacity <= 0 && cb.pcs[0].orbs.is_empty() {
        return None;
    }
    let mut s = vec![Span::styled("Orbs ", dim())];
    for orb in &cb.pcs[0].orbs {
        let (short, color) = text::orb_short(orb.id);
        let p = sts2::core::orbs::passive_val(g, orb).trunc_i32();
        let e = sts2::core::orbs::evoke_val(g, orb).trunc_i32();
        s.push(Span::styled(format!("{short} {p}/{e}  "), Style::default().fg(color)));
    }
    for _ in cb.pcs[0].orbs.len()..cb.pcs[0].orb_capacity.max(0) as usize {
        s.push(Span::styled("( )  ", dim()));
    }
    s.push(Span::styled("passive/evoke", dim()));
    Some(Line::from(s))
}

fn player_lines(sim: &Sim, ui: &UiState, width: u16) -> Vec<Line<'static>> {
    let g = &sim.g;
    let cb = g.combat();
    let focus = region_focus(ui, RegionKind::Allies);
    let aimed = ui.nav.aimed(&ui.screen);
    let bar_w = if width >= 100 { 16 } else { 10 };
    let mut out = Vec::new();
    for (i, &a) in cb.allies.iter().enumerate() {
        let mut st = bold().fg(Color::LightCyan);
        if focus == Some(i) || aimed == Some(a) {
            st = st.add_modifier(Modifier::REVERSED);
        }
        out.push(creature_line(sim, a, Span::raw("   "), st, bar_w));
    }
    let incoming = view::incoming_damage(g);
    let mut s = vec![
        Span::raw("   "),
        Span::styled(format!("Energy {}/{} {ENERGY_ICON}", cb.pcs[0].energy, sts2::core::combat::max_energy(g, PlayerId::P0)), Style::default().fg(Color::Indexed(208)).add_modifier(Modifier::BOLD)),
    ];
    if cb.pcs[0].stars > 0 || g.players[0].character == CharacterId::Regent {
        s.push(Span::styled(format!("  Stars {} {STAR_ICON}", cb.pcs[0].stars), Style::default().fg(Color::LightYellow)));
    }
    s.push(Span::styled(format!("  Turn {}", cb.round), dim()));
    if incoming > 0 {
        let block = g.creature(CreatureId::PLAYER).block;
        s.push(Span::styled(format!("  Incoming {incoming}"), Style::default().fg(if incoming > block { Color::LightRed } else { Color::Gray })));
    }
    out.push(Line::from(s));
    if let Some(l) = orb_line(g) {
        out.push(prefix(l, vec![Span::raw("   ")]));
    }
    if !g.players[0].relics.is_empty() {
        let mut s = vec![Span::styled("   Relics (r) ", dim())];
        for r in &g.players[0].relics {
            let counter = view::relic_counter(g, r.uid).map(|n| format!(" {n}")).unwrap_or_default();
            let st = if view::relic_used_up(g, r.uid) { dim() } else { Style::default().fg(Color::Yellow) };
            s.push(Span::styled(format!("{}{counter}", text::relic_name(r.id)), st));
            s.push(Span::styled(" · ", dim()));
        }
        s.pop();
        out.push(Line::from(s));
    }
    out
}

/// `Potions [Fire Potion] [Block Potion]` with the focused one highlighted.
fn potion_spans(ui: &UiState) -> Vec<Span<'static>> {
    let mut s = vec![Span::styled(" Potions ", dim())];
    let pf = region_focus(ui, RegionKind::Potions);
    let mut any = false;
    if let Some((_, r)) = ui.screen.region(RegionKind::Potions) {
        for (i, e) in r.entries.iter().enumerate() {
            if let Thing::Potion(p) = &e.thing {
                any = true;
                let mut st = Style::default().fg(if e.act.is_none() { Color::DarkGray } else { Color::LightCyan });
                if pf == Some(i) {
                    st = st.add_modifier(Modifier::REVERSED);
                }
                s.push(Span::styled(format!("[{}]", text::potion_name(*p)), st));
                s.push(Span::raw(" "));
            }
        }
    }
    if !any {
        s.push(Span::styled("none ", dim()));
    }
    s
}

fn other_spans(ui: &UiState) -> Vec<Span<'static>> {
    let mut s = Vec::new();
    let of = region_focus(ui, RegionKind::Other);
    if let Some((_, r)) = ui.screen.region(RegionKind::Other) {
        for (i, e) in r.entries.iter().enumerate() {
            let Thing::Button(label) = &e.thing else { continue };
            let mut st = Style::default().fg(Color::Gray);
            if of == Some(i) {
                st = st.add_modifier(Modifier::REVERSED);
            }
            s.push(Span::styled(format!("[{label}]"), st));
            s.push(Span::raw(" "));
        }
    }
    s
}

fn action_bar(sim: &Sim, ui: &UiState) -> Line<'static> {
    let g = &sim.g;
    let cb = g.combat();
    let mut s = potion_spans(ui);
    s.push(Span::styled(format!(" | Draw {} (w)  Discard {} (g)  Exhaust {} (x) | ", cb.pcs[0].draw.len(), cb.pcs[0].discard.len(), cb.pcs[0].exhaust.len()), Style::default().fg(Color::Gray)));
    let bf = region_focus(ui, RegionKind::Buttons);
    if let Some((_, r)) = ui.screen.region(RegionKind::Buttons) {
        for (i, e) in r.entries.iter().enumerate() {
            let mut st = if e.act.is_none() { dim() } else { accent().add_modifier(Modifier::BOLD) };
            if bf == Some(i) {
                st = st.add_modifier(Modifier::REVERSED);
            }
            if let Thing::Button(label) = &e.thing {
                s.push(Span::styled(format!("[{label} (e)]"), st));
                s.push(Span::raw(" "));
            }
        }
    }
    s.extend(other_spans(ui));
    Line::from(s)
}

fn hand_target(ui: &UiState) -> Option<CreatureId> {
    ui.nav.aimed(&ui.screen)
}

fn draw_hand(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState, boxes: bool, side_detail: bool) {
    let g = &sim.g;
    let Some((_, region)) = ui.screen.region(RegionKind::Hand) else {
        boxed(buf, area, "Hand", false, vec![Line::from(Span::styled("Your hand is empty.", dim()))]);
        return;
    };
    let focus = region_focus(ui, RegionKind::Hand);
    let n = region.entries.len();
    let ia = inner(area);
    block(&format!("Hand ({n})"), focus.is_some()).render(area, buf);
    if n == 0 || ia.width == 0 || ia.height == 0 {
        return;
    }
    let target = hand_target(ui);
    let card_w = (ia.width as usize / n).min(26);
    if boxes || (card_w >= 16 && ia.height >= 8 && ia.height <= 14) {
        // A row of card boxes.
        for (i, e) in region.entries.iter().enumerate() {
            let Thing::Card(c) = e.thing else { continue };
            let r = Rect { x: ia.x + (i * card_w) as u16, y: ia.y, width: card_w as u16, height: ia.height };
            let playable = !e.act.is_none();
            let focused = focus == Some(i);
            let inst = g.card(c);
            let border = if focused {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else if playable {
                Style::default().fg(text::card_type_color(inst.ty()))
            } else {
                dim()
            };
            let cost = text::card_cost(g, c);
            let title = format!("{} {}", if i < 10 { ((i + 1) % 10).to_string() } else { " ".into() }, if cost.is_empty() { "-".to_string() } else { cost });
            Block::bordered().border_style(border).title(Span::styled(title, border)).render(r, buf);
            let ir = inner(r);
            let w = ir.width as usize;
            let name_style = if !playable {
                dim()
            } else if inst.is_upgraded() {
                bold().fg(Color::LightGreen)
            } else {
                bold().fg(text::rarity_color(inst.rarity()))
            };
            let mut l = fmt::wrap(&[(text::card_name(g, c), if focused { name_style.add_modifier(Modifier::REVERSED) } else { name_style })], w);
            l.push(Line::from(Span::styled(text::card_type_name(inst.ty()), if playable { Style::default().fg(text::card_type_color(inst.ty())) } else { dim() })));
            let mut desc = text::card_desc(g, c, if focused { target } else { None });
            if !playable {
                for s in desc.iter_mut() {
                    s.1 = dim();
                }
            }
            l.extend(fmt::wrap(&desc, w));
            for m in text::card_mods(g, c) {
                l.push(Line::from(Span::styled(m, Style::default().fg(Color::Magenta))));
            }
            lines(buf, ir, l);
        }
        return;
    }
    // List mode: one line per card, the focused card's full text on the right.
    let detail_w = if side_detail && ia.width >= 60 { (ia.width / 2).min(44) } else { 0 };
    let (list_area, detail_area) = split_left(ia, ia.width - detail_w);
    let start = scroll_for(focus.unwrap_or(0), n, list_area.height as usize);
    let mut out = Vec::new();
    for (i, e) in region.entries.iter().enumerate().skip(start) {
        let Thing::Card(c) = e.thing else { continue };
        let playable = !e.act.is_none();
        let focused = focus == Some(i);
        let key = Span::styled(format!("{} ", if i < 10 { ((i + 1) % 10).to_string() } else { " ".into() }), dim());
        let row = if detail_w > 0 { Line::from(detail::card_header(g, c, Some(playable))) } else { detail::card_row(g, c, Some(playable), if focused { target } else { None }) };
        out.push(prefix(highlight(row, focused), vec![key]));
    }
    lines(buf, list_area, out);
    if detail_w > 0 {
        if let Some(Thing::Card(c)) = region.entries.get(focus.unwrap_or(0)).map(|e| &e.thing) {
            let da = Rect { x: detail_area.x + 1, width: detail_area.width.saturating_sub(1), ..detail_area };
            let mut l = vec![Line::from(Span::styled(text::card_name(g, *c), bold()))];
            l.extend(fmt::wrap(&text::card_desc(g, *c, target), da.width as usize));
            lines(buf, da, l);
        }
    }
}

fn log_lines(ui: &UiState, height: usize, width: usize, scroll_back: usize) -> Vec<Line<'static>> {
    let mut all: Vec<Line<'static>> = Vec::new();
    for segs in ui.log.iter() {
        all.extend(fmt::wrap(segs, width.max(4)));
    }
    let end = all.len().saturating_sub(scroll_back.min(all.len().saturating_sub(height.min(all.len()))));
    let start = end.saturating_sub(height);
    all.drain(start..end).collect()
}

/// Whether the hand is drawn as a row of card boxes (otherwise as a list).
fn hand_boxes(width: u16, height: u16, n: usize) -> bool {
    n > 0 && (width.saturating_sub(2) as usize / n) >= 13 && height >= 30
}

/// Draws the combat screen. Returns the part of it below the player's panel (action bar, hand,
/// bottom log), where a selection raised in the middle of the fight is shown instead.
fn draw_combat(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState) -> Rect {
    let g = &sim.g;
    let cb = g.combat();
    let side_log = area.width >= 110;
    let (main, log_area) = if side_log { split_left(area, area.width - 36) } else { (area, Rect::default()) };
    let alive = cb.enemies.iter().filter(|e| g.is_alive(**e)).count().max(1) as u16;
    let player = player_lines(sim, ui, main.width);
    let player_h = player.len() as u16 + 2;
    let bottom_log_h: u16 = if !side_log && main.height >= 22 { 4 } else { 0 };
    let boxes = hand_boxes(main.width, main.height, cb.pcs[0].hand.len());
    // Enemies get what they need, but the hand keeps at least 6 rows.
    let fixed = player_h + 1 + bottom_log_h;
    let enemies_h = (alive + 2).min(main.height.saturating_sub(fixed + 6).max(3));
    let (enemies_area, rest) = split_top(main, enemies_h);
    let (player_area, rest) = split_top(rest, player_h);
    let (bar_area, rest) = split_top(rest, 1);
    let (rest, blog) = split_bottom(rest, bottom_log_h);
    // Card boxes have a fixed height; spare rows show the focused entry in full.
    let hand_h = if boxes { 13 } else { (cb.pcs[0].hand.len() as u16 + 2).max(6) };
    let (focus_area, hand_area) = if rest.height >= hand_h + 5 { split_bottom(rest, hand_h) } else { (Rect::default(), rest) };
    draw_enemies(buf, enemies_area, sim, ui);
    boxed(buf, player_area, "You", region_focus(ui, RegionKind::Allies).is_some(), player);
    lines(buf, bar_area, vec![action_bar(sim, ui)]);
    if focus_area.height >= 3 {
        let w = inner(focus_area).width as usize;
        let content = match ui.nav.entry(&ui.screen) {
            Some(e) => detail::thing_detail(sim, &e.thing, ui.nav.aimed(&ui.screen), w),
            None => Vec::new(),
        };
        boxed(buf, focus_area, "Focus (i)", false, content);
    }
    draw_hand(buf, hand_area, sim, ui, boxes, focus_area.height < 3);
    if side_log {
        let ia = inner(log_area);
        boxed(buf, log_area, "Log (o)", false, log_lines(ui, ia.height as usize, ia.width as usize, 0));
    } else if bottom_log_h > 0 {
        let ia = inner(blog);
        boxed(buf, blog, "Log (o)", false, log_lines(ui, ia.height as usize, ia.width as usize, 0));
    }
    Rect { x: main.x, y: bar_area.y, width: main.width, height: (main.y + main.height).saturating_sub(bar_area.y) }
}

// ------------------------------------------------------------------ menus over the combat screen

fn draw_menu(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState) {
    let Mode::Menu { cursor } = ui.nav.mode else { return };
    let Some(e) = ui.nav.entry(&ui.screen) else { return };
    let Act::Menu(items) = &e.act else { return };
    let title = detail::thing_row(sim, &e.thing, None).spans.first().map(|s| s.content.to_string()).unwrap_or_default();
    let mut out: Vec<Line<'static>> = Vec::new();
    for (i, (label, _)) in items.iter().enumerate() {
        out.push(highlight(Line::from(Span::raw(format!(" {} {label} ", i + 1))), i == cursor));
    }
    let w = 44u16.min(area.width);
    // Below the actions: what the thing is (a potion's usage explains a missing "Use").
    out.extend(detail::thing_detail(sim, &e.thing, None, w as usize - 2).into_iter().skip(1));
    let r = centered(area, w, out.len() as u16 + 2);
    Clear.render(r, buf);
    boxed(buf, r, &title, true, out);
}

// ------------------------------------------------------------------ choices

fn list_and_detail(buf: &mut Buffer, area: Rect, title: &str, rows: Vec<Line<'static>>, cursor: Option<usize>, focused: bool, detail_of: impl FnOnce(usize) -> Vec<Line<'static>>) {
    let wide = area.width >= 96;
    let (list_area, detail_area) = if wide {
        split_left(area, area.width * 55 / 100)
    } else {
        let dh = (area.height / 2).clamp(0, 10);
        split_bottom(area, if area.height >= 10 { dh } else { 0 })
    };
    let ia = inner(list_area);
    let start = scroll_for(cursor.unwrap_or(0), rows.len(), ia.height as usize);
    let total = rows.len();
    let shown: Vec<Line<'static>> = rows.into_iter().enumerate().skip(start).map(|(i, l)| highlight(l, cursor == Some(i) && focused)).collect();
    let title = if total > ia.height as usize && ia.height > 0 { format!("{title} [{}/{total}]", cursor.map_or(0, |c| c + 1)) } else { title.to_string() };
    boxed(buf, list_area, &title, focused, shown);
    if detail_area.width > 2 && detail_area.height > 2 {
        let w = inner(detail_area).width as usize;
        boxed(buf, detail_area, "Details", false, detail_of(w));
    }
}

fn option_rows(sim: &Sim, region: &Region) -> Vec<Line<'static>> {
    region
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let key = if i < 10 { format!("{} ", (i + 1) % 10) } else { "  ".to_string() };
            let mark = if e.picked { Span::styled("[x] ", Style::default().fg(Color::LightGreen)) } else { Span::raw("") };
            let mut row = detail::thing_row(sim, &e.thing, None);
            if e.act.is_none() && !e.picked {
                for s in row.spans.iter_mut() {
                    s.style = dim();
                }
            }
            prefix(row, vec![Span::styled(key, dim()), mark])
        })
        .collect()
}

fn button_line(ui: &UiState) -> Line<'static> {
    let mut s: Vec<Span<'static>> = Vec::new();
    let focus = region_focus(ui, RegionKind::Buttons);
    if let Some((_, r)) = ui.screen.region(RegionKind::Buttons) {
        for (i, e) in r.entries.iter().enumerate() {
            let Thing::Button(label) = &e.thing else { continue };
            let key = match e.act {
                Act::Do(Action::Confirm) => "c",
                Act::Do(Action::Skip) => "n",
                _ => "",
            };
            let mut st = accent().add_modifier(Modifier::BOLD);
            if focus == Some(i) {
                st = st.add_modifier(Modifier::REVERSED);
            }
            let key = if key.is_empty() && ui.screen.region(RegionKind::Grid).is_some() && i == 0 { "t" } else { key };
            s.push(Span::styled(if key.is_empty() { format!("[{label}]") } else { format!("[{label} ({key})]") }, st));
            s.push(Span::raw("  "));
        }
    }
    if ui.screen.region(RegionKind::Potions).is_some() {
        s.extend(potion_spans(ui));
        s.push(Span::styled("(p) ", dim()));
    }
    s.extend(other_spans(ui));
    Line::from(s)
}

/// The Crystal Sphere: the board on the left, the state of the divination on the right.
fn draw_sphere(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState, sphere: &Board, title: &str) {
    let Some((_, region)) = ui.screen.region(RegionKind::Grid) else { return };
    let cols = region.cols.max(1);
    let focus = region_focus(ui, RegionKind::Grid);
    let cur = focus.or_else(|| ui.screen.region(RegionKind::Grid).and_then(|(i, _)| ui.nav.cursors.get(i).copied())).unwrap_or(0);
    let (cx, cy) = ((cur % cols) as i32, (cur / cols) as i32);
    let cell_w: usize = if area.width >= 100 { 3 } else { 2 };
    let board_w = (cols * cell_w + 3) as u16;
    let (board, side) = split_left(area, board_w.min(area.width));
    let mut out: Vec<Line<'static>> = Vec::new();
    let big = sphere.tool == BoardTool::Big;
    for y in 0..sphere.height as usize {
        let mut spans: Vec<Span<'static>> = vec![Span::raw(" ")];
        for x in 0..sphere.width as usize {
            let c = sphere.cell(x, y).unwrap_or(BoardCell::Hidden);
            let (symbol, _, color) = text::sphere_symbol(c);
            let (glyph, mut st) = match c {
                BoardCell::Hidden => ("▒".repeat(cell_w - 1), Style::default().fg(Color::Blue)),
                BoardCell::Empty => ("·".to_string(), dim()),
                BoardCell::Item(_) => (symbol.to_string(), Style::default().fg(color).add_modifier(Modifier::BOLD)),
            };
            let here = (x as i32, y as i32) == (cx, cy);
            // The cells the selected tool would uncover.
            let in_reach = focus.is_some() && (here || (big && (x as i32 - cx).abs() <= 1 && (y as i32 - cy).abs() <= 1));
            if in_reach && c == BoardCell::Hidden {
                st = Style::default().fg(Color::Yellow);
            }
            if here && focus.is_some() {
                st = st.add_modifier(Modifier::REVERSED | Modifier::BOLD);
            }
            let pad = cell_w.saturating_sub(glyph.chars().count());
            spans.push(Span::styled(glyph, st));
            spans.push(Span::raw(" ".repeat(pad)));
        }
        out.push(Line::from(spans));
    }
    boxed(buf, board, title, focus.is_some(), out);
    if side.width < 12 {
        return;
    }
    let w = side.width.saturating_sub(2) as usize;
    let mut info: Vec<Line<'static>> = Vec::new();
    info.extend(fmt::wrap(&fmt::format(loc::raw("events", "CRYSTAL_SPHERE.minigame.divinationsRemain"), &fmt::Vars::new().int("Count", sphere.divinations_left as i64), Style::default()), w));
    let tool = loc::raw("events", if big { "CRYSTAL_SPHERE.button.DIVINATION_LABEL_BIG" } else { "CRYSTAL_SPHERE.button.DIVINATION_LABEL_SMALL" });
    info.push(Line::from(vec![Span::styled("Tool: ", dim()), Span::styled(tool.to_string(), accent().add_modifier(Modifier::BOLD)), Span::styled(if big { " (3x3)" } else { " (1 cell)" }, dim())]));
    info.push(Line::default());
    if let Some(e) = region.entries.get(cur) {
        info.extend(detail::thing_detail(sim, &e.thing, None, w));
        info.push(Line::default());
    }
    let mut legend: Vec<Span<'static>> = Vec::new();
    for item in text::SPHERE_ITEMS {
        let (c, name, color) = text::sphere_symbol(BoardCell::Item(item));
        legend.push(Span::styled(format!("{c} "), Style::default().fg(color).add_modifier(Modifier::BOLD)));
        legend.push(Span::styled(format!("{name}   "), dim()));
    }
    let segs: Vec<fmt::Seg> = legend.into_iter().map(|s| (s.content.to_string(), s.style)).collect();
    info.extend(fmt::wrap(&segs, w));
    if side.height as usize > info.len() + 6 {
        info.push(Line::default());
        info.extend(fmt::wrap(&fmt::format(loc::raw("events", "CRYSTAL_SPHERE.minigame.instructions.description"), &fmt::Vars::new(), dim()), w));
    }
    boxed(buf, side, loc::raw("events", "CRYSTAL_SPHERE.minigame.instructions.title"), false, info);
}

fn draw_choice(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState, kind: SelectKind) {
    let g = &sim.g;
    let Some((req, partial)) = sim.pending_choice() else { return };
    let title = text::choice_title(g, req);
    let mut header: Vec<Line<'static>> = Vec::new();
    let w = area.width.saturating_sub(2) as usize;
    match kind {
        SelectKind::Event => {
            header.extend(fmt::wrap(&text::event_page_for(g, req), w));
        }
        SelectKind::Shop if text::is_fake_merchant(req) => {
            header.extend(fmt::wrap(&text::event_page(g, "FAKE_MERCHANT"), w));
            header.push(Line::from(vec![Span::raw("Your gold: "), Span::styled(g.players[0].gold.to_string(), accent())]));
        }
        SelectKind::Shop => header.push(Line::from(vec![Span::raw("Your gold: "), Span::styled(g.players[0].gold.to_string(), accent())])),
        SelectKind::RestSite => {
            let p = &g.creatures[0];
            header.push(Line::from(format!("HP {}/{}", p.hp, p.max_hp)));
        }
        SelectKind::Rewards | SelectKind::Treasure | SelectKind::DiscardPotion | SelectKind::CardReward | SelectKind::Options | SelectKind::ChooseARelic => {}
        _ => {
            let mut l = fmt::wrap(&text::choice_prompt(g, req), w);
            if req.max > 1 || req.min != req.max {
                l.push(Line::from(Span::styled(format!("Picked {}/{}", partial.len(), req.max), dim())));
            }
            if req.pile != PileType::None && kind == SelectKind::CombatPile {
                l.push(Line::from(Span::styled(format!("From: {}", text::pile_name(req.pile)), dim())));
            }
            header.extend(l);
        }
    }
    // The page text may not crowd out the options.
    let max_header = area.height.saturating_sub(8).max(1) as usize;
    if header.len() > max_header {
        header.truncate(max_header.saturating_sub(1));
        header.push(Line::from(Span::styled("... (i on an option for details, o for the log)", dim())));
    }
    let header_h = if header.is_empty() { 0 } else { header.len() as u16 + 2 };
    let (head_area, rest) = split_top(area, header_h);
    if header_h > 0 {
        boxed(buf, head_area, &title, false, header);
    }
    let (body, buttons) = split_bottom(rest, 1);
    lines(buf, buttons, vec![button_line(ui)]);
    if let Some(sphere) = text::sphere_of(req) {
        draw_sphere(buf, body, sim, ui, sphere, &title);
        return;
    }
    let Some((_, region)) = ui.screen.region(RegionKind::Options) else {
        boxed(buf, body, &title, false, vec![Line::from(Span::styled("Nothing to choose.", dim()))]);
        return;
    };
    let focus = region_focus(ui, RegionKind::Options);
    let rows = option_rows(sim, region);
    let cur = focus.or_else(|| ui.screen.region(RegionKind::Options).and_then(|(i, _)| ui.nav.cursors.get(i).copied()));
    let list_title = if header_h > 0 { "Options".to_string() } else { title };
    list_and_detail(buf, body, &list_title, rows, cur, focus.is_some(), |w| match region.entries.get(cur.unwrap_or(0)) {
        Some(e) => detail::thing_detail(sim, &e.thing, None, w),
        None => Vec::new(),
    });
}

// ------------------------------------------------------------------ game over

fn draw_over(buf: &mut Buffer, area: Rect, sim: &Sim, victory: bool) {
    let g = &sim.g;
    let banner = if victory { loc::raw("game_over_screen", "BANNER.trueWin") } else { loc::raw("game_over_screen", "BANNER.lose2") };
    let p = &g.creatures[0];
    let score = |key: &str, var: &str, v: i64| Line::from(fmt::format_plain(loc::raw("game_over_screen", key), &fmt::Vars::new().int(var, v)));
    let mut out = vec![
        Line::default(),
        Line::from(Span::styled(banner.to_string(), bold().fg(if victory { Color::LightGreen } else { Color::LightRed }))),
        Line::default(),
        Line::from(format!("{}  -  HP {}/{}", text::character_name(g.players[0].character), p.hp.max(0), p.max_hp)),
    ];
    if let Some(run) = g.run.as_deref() {
        let sum = view::run_summary(g);
        let act = run.acts.get(g.act_index as usize).map(|a| text::act_name(a.id)).unwrap_or_default();
        out.push(score("SCORE_LINE.floorsClimbed", "FloorCount", sum.floors as i64));
        out.push(Line::from(format!("Act {} {act}", sum.act).trim_end().to_string()));
        out.push(score("SCORE_LINE.bossesSlain", "BossCount", sum.bosses_slain as i64));
        if !sum.bosses.is_empty() {
            let names: Vec<String> = sum.bosses.iter().map(|b| text::encounter_name(*b)).collect();
            out.push(Line::from(Span::styled(format!("  {}", names.join(", ")), dim())));
        }
        out.push(score("SCORE_LINE.elitesKilled", "EliteCount", sum.elites_slain as i64));
        out.push(score("SCORE_LINE.ascension", "AscensionLevel", g.ascension as i64));
    } else {
        out.push(Line::from("Sandbox combat finished."));
    }
    out.push(Line::from(format!("Gold: {}   Deck: {} cards   Relics: {}", g.players[0].gold, g.players[0].deck.len(), g.players[0].relics.len())));
    out.push(Line::from(Span::styled(format!("Seed: {}", g.seed_string), dim())));
    out.push(Line::default());
    if !victory {
        let n = (g.seed % 17) as usize;
        out.push(Line::from(Span::styled(loc::raw("game_over_screen", &format!("QUOTES.{n:02}")).to_string(), Style::default().add_modifier(Modifier::ITALIC))));
        out.push(Line::default());
    }
    out.push(Line::from(Span::styled("d deck   r relics   o log   q quit", dim())));
    let r = centered(area, 60, out.len() as u16 + 2);
    boxed(buf, r, if victory { "Victory" } else { "Game Over" }, true, out);
}

// ------------------------------------------------------------------ popups

const HELP: &[(&str, &str)] = &[
    ("arrows / h j k l", "move within a region (or between regions on the other axis)"),
    ("tab / shift-tab", "cycle focus regions"),
    ("enter / space", "act on the focused entry (play, choose, travel, buy)"),
    ("1-9, 0", "pick directly from the main list (hand, options, targets)"),
    ("e", "end turn"),
    ("c / n", "confirm a multi-pick / skip, leave or proceed"),
    ("enter on [x]", "take back a pick of a multi-pick that is not confirmed yet"),
    ("t", "Crystal Sphere: switch between the big and the small divination"),
    ("esc", "cancel targeting, close a popup"),
    ("i", "details of the focused card, relic, potion, enemy or option"),
    ("d / r / p / m", "deck, relics, potions (use / discard: also on room screens), map"),
    ("w / g / x", "draw pile (sorted), discard pile, exhausted cards"),
    ("o", "combat log"),
    ("S / L", "save / load (the --save file, by default sts2-tui.save)"),
    ("q", "quit"),
    ("?", "this help"),
];

fn text_popup(buf: &mut Buffer, area: Rect, title: &str, content: Vec<Line<'static>>, scroll: usize, w: u16) {
    let r = centered(area, w.min(area.width.saturating_sub(2)).max(20), (content.len() as u16 + 2).min(area.height.saturating_sub(2)).max(5));
    Clear.render(r, buf);
    let h = inner(r).height as usize;
    let start = scroll.min(content.len().saturating_sub(h));
    boxed(buf, r, title, true, content.into_iter().skip(start).collect());
}

fn draw_popup(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState, popup: &Popup) {
    let g = &sim.g;
    match &popup.kind {
        PopupKind::Help => {
            let out = HELP.iter().map(|(k, d)| Line::from(vec![Span::styled(format!("{k:<18}"), accent()), Span::raw(*d)])).collect();
            text_popup(buf, area, "Help", out, popup.cursor, 84);
        }
        PopupKind::ConfirmQuit => {
            text_popup(buf, area, "Quit", vec![Line::default(), Line::from("  Quit the game? (y / n)  "), Line::default()], 0, 34);
        }
        PopupKind::Log => {
            let r = centered(area, area.width.saturating_sub(6).max(20), area.height.saturating_sub(2).max(5));
            Clear.render(r, buf);
            let ia = inner(r);
            let mut l = log_lines(ui, ia.height as usize, ia.width as usize, popup.cursor);
            if ui.log.is_empty() {
                l.push(Line::from(Span::styled("Nothing has happened yet.", dim())));
            }
            boxed(buf, r, "Log", true, l);
        }
        PopupKind::Map => {
            let r = centered(area, area.width.saturating_sub(4).max(20), area.height.saturating_sub(1).max(5));
            Clear.render(r, buf);
            draw_map(buf, r, sim, ui, false, popup.cursor as isize - (crate::ui::MAX_SCROLL / 2) as isize);
        }
        PopupKind::Detail(thing) => {
            let w = 64u16.min(area.width.saturating_sub(4)).max(20);
            let target = None;
            let content = detail::thing_detail(sim, thing, target, w as usize - 2);
            text_popup(buf, area, "Details", content, popup.cursor, w);
        }
        kind => {
            let things = popup_things(sim, kind);
            let title = match kind {
                PopupKind::Deck => format!("Deck ({})", things.len()),
                PopupKind::Relics => format!("Relics ({})", things.len()),
                PopupKind::Potions => format!("Potions ({}/{})", things.len(), g.players[0].potions.len()),
                PopupKind::Pile(p) => format!("{} ({})", text::pile_name(*p), things.len()),
                _ => String::new(),
            };
            let r = centered(area, area.width.saturating_sub(4).max(20), area.height.saturating_sub(1).max(5));
            Clear.render(r, buf);
            if things.is_empty() {
                boxed(buf, r, &title, true, vec![Line::from(Span::styled("Empty.", dim()))]);
                return;
            }
            let rows: Vec<Line<'static>> = things.iter().map(|t| detail::thing_row(sim, t, None)).collect();
            let cursor = popup.cursor.min(things.len() - 1);
            list_and_detail(buf, r, &title, rows, Some(cursor), true, |w| detail::thing_detail(sim, &things[cursor], None, w));
        }
    }
}

// ------------------------------------------------------------------ entry point

/// Draws the whole UI into `buf`.
pub fn draw_buf(buf: &mut Buffer, area: Rect, sim: &Sim, ui: &UiState) {
    if area.width < 20 || area.height < 6 {
        lines(buf, area, vec![Line::from("Terminal too small.")]);
        return;
    }
    let (top, rest) = split_top(area, 1);
    let (body, bottom) = split_bottom(rest, 1);
    lines(buf, top, vec![top_bar(sim, ui, area.width)]);
    lines(buf, bottom, vec![hint_line(ui, area.width)]);
    let in_combat = sim.g.combat.as_deref().is_some_and(|c| !c.allies.is_empty());
    match ui.screen.kind {
        ScreenKind::Map => {
            let has_bar = ui.screen.region(RegionKind::Potions).is_some() || ui.screen.region(RegionKind::Other).is_some();
            let (map_area, bar) = split_bottom(body, if has_bar && body.height > 6 { 1 } else { 0 });
            // The event that has just finished says its last words above the map.
            let map_area = match text::event_closing(&sim.g) {
                Some((title, segs)) if map_area.height >= 14 && map_area.width >= 30 => {
                    let mut l = fmt::wrap(&segs, map_area.width.saturating_sub(2) as usize);
                    let max = (map_area.height as usize / 3).saturating_sub(2).max(1);
                    if l.len() > max {
                        l.truncate(max.saturating_sub(1));
                        l.push(Line::from(Span::styled("... (o for the log)", dim())));
                    }
                    let (head, rest) = split_top(map_area, l.len() as u16 + 2);
                    boxed(buf, head, &title, false, l);
                    rest
                }
                _ => map_area,
            };
            draw_map(buf, map_area, sim, ui, true, 0);
            let mut s = potion_spans(ui);
            s.push(Span::styled(" (p, enter: use / discard)  ", dim()));
            s.extend(other_spans(ui));
            lines(buf, bar, vec![Line::from(s)]);
            draw_menu(buf, body, sim, ui);
        }
        ScreenKind::Combat if in_combat => {
            draw_combat(buf, body, sim, ui);
            draw_menu(buf, body, sim, ui);
        }
        ScreenKind::Combat => {}
        ScreenKind::Choice(kind) => {
            let combat_choice = matches!(kind, SelectKind::Hand | SelectKind::HandForDiscard | SelectKind::HandForUpgrade | SelectKind::CombatPile | SelectKind::ChooseACard);
            if combat_choice && in_combat && sim.g.combat().in_progress && body.height >= 20 {
                // A selection raised mid-combat keeps the enemies and the player in view and takes
                // the place of the hand; when that leaves too little room it takes the whole screen.
                let lower = draw_combat(buf, body, sim, ui);
                let r = if lower.height >= 12 { lower } else { body };
                Clear.render(r, buf);
                draw_choice(buf, r, sim, ui, kind);
            } else {
                draw_choice(buf, body, sim, ui, kind);
            }
            draw_menu(buf, body, sim, ui);
        }
        ScreenKind::Over { victory } => draw_over(buf, body, sim, victory),
    }
    for p in &ui.nav.popups {
        draw_popup(buf, body, sim, ui, p);
    }
}

pub fn draw(f: &mut Frame, sim: &Sim, ui: &UiState) {
    let area = f.area();
    draw_buf(f.buffer_mut(), area, sim, ui);
}
