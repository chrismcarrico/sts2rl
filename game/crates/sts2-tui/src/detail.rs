//! One-line rows and full descriptions of the things a screen shows.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use sts2::core::exec::{BoardCell, BoardTool, ChoiceItem, SelectKind};
use sts2::core::map::MapPointType;
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::view;
use sts2::*;

use crate::fmt::{self, Seg};
use crate::loc;
use crate::model::Thing;
use crate::text;

pub fn dim() -> Style {
    Style::default().fg(Color::DarkGray)
}
pub fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}
fn gold() -> Style {
    Style::default().fg(Color::Yellow)
}

fn plain_line(s: impl Into<String>, st: Style) -> Line<'static> {
    Line::from(Span::styled(s.into(), st))
}

fn push_wrapped(out: &mut Vec<Line<'static>>, segs: &[Seg], width: usize) {
    out.extend(fmt::wrap(segs, width));
}

fn card_valid(g: &Game, c: CardUid) -> bool {
    c.idx() < g.cards.len()
}

/// `[2] Bash+  Attack` as spans (cost, name, type).
pub fn card_header(g: &Game, c: CardUid, playable: Option<bool>) -> Vec<Span<'static>> {
    if !card_valid(g, c) {
        return vec![Span::styled("?", dim())];
    }
    let inst = g.card(c);
    let cost = text::card_cost(g, c);
    let off = playable == Some(false);
    let name_style = if off { dim() } else { Style::default().fg(text::rarity_color(inst.rarity())).add_modifier(Modifier::BOLD) };
    let name_style = if inst.is_upgraded() && !off { name_style.fg(Color::LightGreen) } else { name_style };
    let mut spans = vec![
        Span::styled(format!("{:>3} ", if cost.is_empty() { "-".to_string() } else { cost }), if off { dim() } else { Style::default().fg(Color::Indexed(208)) }),
        Span::styled(text::card_name(g, c), name_style),
    ];
    spans.push(Span::styled(format!("  {}", text::card_type_name(inst.ty())), if off { dim() } else { Style::default().fg(text::card_type_color(inst.ty())) }));
    for m in text::card_mods(g, c) {
        spans.push(Span::styled(format!("  {m}"), Style::default().fg(Color::Magenta)));
    }
    spans
}

/// A one-line row for a card: header plus its description flattened.
pub fn card_row(g: &Game, c: CardUid, playable: Option<bool>, target: Option<CreatureId>) -> Line<'static> {
    let mut spans = card_header(g, c, playable);
    if card_valid(g, c) {
        spans.push(Span::raw("  "));
        for (t, st) in text::card_desc(g, c, target) {
            spans.push(Span::styled(t.replace('\n', " "), if playable == Some(false) { dim() } else { st }));
        }
    }
    Line::from(spans)
}

fn keyword_tips(g: &Game, c: CardUid, out: &mut Vec<Line<'static>>, width: usize) {
    let kw = sts2::core::card::keywords(g, c);
    let all = [
        (Keywords::EXHAUST, "EXHAUST"),
        (Keywords::ETHEREAL, "ETHEREAL"),
        (Keywords::INNATE, "INNATE"),
        (Keywords::UNPLAYABLE, "UNPLAYABLE"),
        (Keywords::RETAIN, "RETAIN"),
        (Keywords::SLY, "SLY"),
        (Keywords::ETERNAL, "ETERNAL"),
    ];
    for (k, slug) in all {
        if kw.contains(k) {
            let tpl = format!("[gold]{}[/gold]: {}", loc::raw("card_keywords", &format!("{slug}.title")), loc::raw("card_keywords", &format!("{slug}.description")));
            push_wrapped(out, &fmt::format(&tpl, &fmt::Vars::new(), dim()), width);
        }
    }
}

pub fn card_detail(g: &Game, c: CardUid, target: Option<CreatureId>, show_upgrade: bool, width: usize) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    if !card_valid(g, c) {
        return out;
    }
    let inst = g.card(c);
    out.push(Line::from(card_header(g, c, None)));
    out.push(plain_line(format!("{} {}", text::rarity_name(inst.rarity()), text::card_type_name(inst.ty())).trim().to_string(), dim()));
    out.push(Line::default());
    push_wrapped(&mut out, &text::card_desc(g, c, target), width);
    if let Some(e) = &inst.enchant {
        out.push(Line::default());
        out.push(plain_line(format!("Enchantment: {}", text::enchantment_name(e.id)), Style::default().fg(Color::Magenta)));
        push_wrapped(&mut out, &text::enchantment_desc(g, e.id, e.amount), width);
    }
    if let Some(a) = &inst.afflict {
        out.push(Line::default());
        out.push(plain_line(format!("Affliction: {}", text::affliction_name(a.id)), Style::default().fg(Color::Magenta)));
        push_wrapped(&mut out, &text::affliction_desc(g, a.id, a.amount), width);
    }
    let before = out.len();
    out.push(Line::default());
    keyword_tips(g, c, &mut out, width);
    if out.len() == before + 1 {
        out.pop();
    }
    if show_upgrade && inst.is_upgradable() {
        let mut g2 = g.clone();
        sts2::core::card::upgrade_internal(&mut g2, c);
        out.push(Line::default());
        out.push(Line::from(vec![Span::styled("Upgraded: ", Style::default().fg(Color::LightGreen)), Span::styled(text::card_name(&g2, c), bold())]));
        push_wrapped(&mut out, &text::card_desc(&g2, c, target), width);
    }
    out
}

pub fn relic_row(g: &Game, id: RelicId) -> Line<'static> {
    let mut spans = vec![Span::styled(text::relic_name(id), gold().add_modifier(Modifier::BOLD))];
    if let Some(r) = g.get_relic_of(PlayerId::P0, id) {
        if let Some(n) = view::relic_counter(g, r) {
            spans.push(Span::styled(format!(" ({n})"), Style::default().fg(Color::LightCyan)));
        }
        if view::relic_used_up(g, r) {
            spans.push(Span::styled(" (used up)", dim()));
        }
    }
    spans.push(Span::raw("  "));
    for (t, st) in text::relic_desc(g, id) {
        spans.push(Span::styled(t.replace('\n', " "), st));
    }
    Line::from(spans)
}

pub fn relic_detail(g: &Game, id: RelicId, width: usize) -> Vec<Line<'static>> {
    relic_detail_with(g, id, None, width)
}

/// A relic an event offers: its offer wording (`eventDescription`) where the relic has one.
pub fn relic_detail_offer(g: &Game, id: RelicId, state: Option<[i32; 6]>, width: usize) -> Vec<Line<'static>> {
    let mut out = vec![plain_line(text::relic_name(id), gold().add_modifier(Modifier::BOLD)), plain_line(text::relic_rarity_name(id.def().rarity), dim()), Line::default()];
    push_wrapped(&mut out, &text::offered_relic_desc(g, id, state), width);
    out
}

/// [`relic_detail`] of a relic on offer; `state` are the slots of a pre-configured instance.
pub fn relic_detail_with(g: &Game, id: RelicId, state: Option<[i32; 6]>, width: usize) -> Vec<Line<'static>> {
    let mut out = vec![plain_line(text::relic_name(id), gold().add_modifier(Modifier::BOLD)), plain_line(text::relic_rarity_name(id.def().rarity), dim()), Line::default()];
    push_wrapped(&mut out, &text::relic_desc_with(g, id, state), width);
    if let Some(r) = g.get_relic_of(PlayerId::P0, id) {
        if let Some(n) = view::relic_counter(g, r) {
            out.push(plain_line(format!("Counter: {n}"), Style::default().fg(Color::LightCyan)));
        }
        if view::relic_used_up(g, r) {
            out.push(plain_line("This relic was all used up.", Style::default().fg(Color::LightRed)));
        }
    }
    out
}

pub fn potion_row(g: &Game, id: PotionId) -> Line<'static> {
    let mut spans = vec![Span::styled(text::potion_name(id), Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD)), Span::raw("  ")];
    for (t, st) in text::potion_desc(g, id) {
        spans.push(Span::styled(t.replace('\n', " "), st));
    }
    Line::from(spans)
}

pub fn potion_detail(g: &Game, id: PotionId, width: usize) -> Vec<Line<'static>> {
    let d = id.def();
    let usage = match d.usage {
        PotionUsage::CombatOnly => "Combat only",
        PotionUsage::AnyTime => "Any time",
        PotionUsage::Automatic => "Automatic",
        PotionUsage::None => "",
    };
    let mut out = vec![
        plain_line(text::potion_name(id), Style::default().fg(Color::LightCyan).add_modifier(Modifier::BOLD)),
        plain_line(format!("{:?} Potion  {usage}", d.rarity), dim()),
        Line::default(),
    ];
    push_wrapped(&mut out, &text::potion_desc(g, id), width);
    out
}

/// `Vulnerable 2, Strength 3` as spans coloured by buff / debuff.
pub fn power_spans(g: &Game, c: CreatureId) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    if g.combat.is_none() {
        return spans;
    }
    for p in g.powers_of(c) {
        let inst = g.power(p);
        let (amount, ty) = view::power_display(g, p);
        let color = match ty {
            PowerType::Buff => Color::LightGreen,
            PowerType::Debuff => Color::LightRed,
            PowerType::None => Color::Gray,
        };
        if !spans.is_empty() {
            spans.push(Span::raw(" "));
        }
        let name = text::power_name(inst.id);
        let label = if inst.id.def().stack == PowerStackType::Single { name } else { format!("{name} {amount}") };
        spans.push(Span::styled(label, Style::default().fg(color)));
    }
    spans
}

pub fn hp_text(cr: &Creature) -> String {
    match cr.hp_display {
        HpDisplay::InfiniteWithoutNumbers => "∞".to_string(),
        HpDisplay::InfiniteWithNumbers => format!("{}/∞", cr.hp),
        HpDisplay::Normal => format!("{}/{}", cr.hp, cr.max_hp),
    }
}

/// A fixed-width HP bar.
pub fn hp_bar(cr: &Creature, width: usize) -> Vec<Span<'static>> {
    let width = width.max(1);
    let frac = if cr.max_hp > 0 && !cr.hp_display.is_infinite() { (cr.hp.max(0) as f64 / cr.max_hp as f64).min(1.0) } else { 1.0 };
    let filled = ((frac * width as f64).ceil() as usize).min(width);
    let filled = if cr.hp > 0 { filled.max(1) } else { 0 };
    let color = if cr.block > 0 {
        Color::LightBlue
    } else if frac > 0.5 {
        Color::Green
    } else if frac > 0.25 {
        Color::Yellow
    } else {
        Color::Red
    };
    vec![Span::styled("█".repeat(filled), Style::default().fg(color)), Span::styled("░".repeat(width - filled), dim())]
}

pub fn intent_spans(g: &Game, c: CreatureId) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    if g.creature(c).monster.is_none() || g.combat.is_none() {
        return spans;
    }
    for v in view::monster_intents(g, c) {
        let (label, color) = text::intent_short(&v);
        if !spans.is_empty() {
            spans.push(Span::raw(" + "));
        }
        spans.push(Span::styled(label, Style::default().fg(color).add_modifier(Modifier::BOLD)));
    }
    spans
}

pub fn creature_detail(g: &Game, c: CreatureId, width: usize) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    let Some(cr) = g.creatures.get(c.idx()) else { return out };
    out.push(plain_line(text::creature_name(g, c), bold()));
    let mut l = vec![Span::raw(format!("HP {}", hp_text(cr)))];
    if cr.block > 0 {
        l.push(Span::styled(format!("  Block {}", cr.block), Style::default().fg(Color::LightBlue)));
    }
    out.push(Line::from(l));
    if g.combat.is_none() || !cr.in_combat {
        return out;
    }
    if let Some(m) = cr.monster.as_ref().filter(|_| cr.side == CombatSide::Enemy) {
        out.push(Line::default());
        if let Some(id) = view::monster_move_id(g, c) {
            out.push(Line::from(vec![Span::styled("Next move: ", dim()), Span::styled(text::move_name(m.id, id), gold())]));
        }
        for v in view::monster_intents(g, c) {
            push_wrapped(&mut out, &text::intent_desc(&v), width);
        }
        let moves: Vec<String> = view::monster_move_ids(g, c).into_iter().map(|id| text::move_name(m.id, id)).collect();
        if !moves.is_empty() {
            push_wrapped(&mut out, &[(format!("Moves: {}", moves.join(", ")), dim())], width);
        }
    }
    let powers: Vec<PowerRef> = g.powers_of(c).collect();
    if !powers.is_empty() {
        out.push(Line::default());
    }
    for p in powers {
        let inst = g.power(p);
        let (amount, ty) = view::power_display(g, p);
        let color = if ty == PowerType::Debuff { Color::LightRed } else { Color::LightGreen };
        let mut segs: Vec<Seg> = vec![(format!("{} {amount}: ", text::power_name(inst.id)), Style::default().fg(color).add_modifier(Modifier::BOLD))];
        segs.extend(text::power_desc(g, p));
        push_wrapped(&mut out, &segs, width);
    }
    if cr.is_player {
        let cb = g.combat();
        if cb.pcs[0].orb_capacity > 0 || !cb.pcs[0].orbs.is_empty() {
            out.push(Line::default());
            out.push(plain_line(format!("Orbs ({}/{})", cb.pcs[0].orbs.len(), cb.pcs[0].orb_capacity), bold()));
            for orb in &cb.pcs[0].orbs {
                let mut segs: Vec<Seg> = vec![(format!("{}: ", text::orb_name(orb.id)), Style::default().fg(text::orb_short(orb.id).1).add_modifier(Modifier::BOLD))];
                segs.extend(text::orb_desc(g, orb));
                push_wrapped(&mut out, &segs, width);
            }
        }
    }
    out
}

fn point_desc(t: MapPointType) -> &'static str {
    let slug = match t {
        MapPointType::Unknown => "UNKNOWN",
        MapPointType::Shop => "MERCHANT",
        MapPointType::Treasure => "TREASURE",
        MapPointType::RestSite => "REST",
        MapPointType::Monster => "ENEMY",
        MapPointType::Elite => "ELITE",
        MapPointType::Boss => "BOSS",
        MapPointType::Ancient => "ANCIENT",
        MapPointType::Unassigned => return "",
    };
    loc::raw("map", &format!("LEGEND_{slug}.hoverTip.description"))
}

fn price_line(cost: i32, affordable: bool) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("Price: {cost} Gold"), if affordable { gold() } else { Style::default().fg(Color::LightRed) }),
        Span::styled(if affordable { "" } else { "  (cannot afford)" }, dim()),
    ])
}

/// One-line row of a non-card option.
pub fn item_row(sim: &Sim, item: &ChoiceItem) -> Line<'static> {
    let g = &sim.g;
    match item {
        ChoiceItem::Card(c) => card_row(g, *c, None, None),
        ChoiceItem::Relic(r) => relic_row(g, *r),
        ChoiceItem::Potion(p) => potion_row(g, *p),
        ChoiceItem::Gold(_) => plain_line(text::item_label(g, item), gold()),
        ChoiceItem::CardPack(cards) => {
            let names: Vec<String> = cards.iter().filter(|c| card_valid(g, **c)).map(|c| text::card_name(g, *c)).collect();
            Line::from(vec![Span::styled(text::item_label(g, item), bold()), Span::styled(if names.is_empty() { String::new() } else { format!("  ({})", names.join(", ")) }, dim())])
        }
        ChoiceItem::ShopEntry { entry, cost, affordable } => {
            let price = Span::styled(format!("{cost:>4}g "), if *affordable { gold() } else { Style::default().fg(Color::LightRed) });
            let mut rest = match entry {
                ShopEntryInfo::Card { card, on_sale, .. } => {
                    let mut l = card_row(g, *card, Some(*affordable), None).spans;
                    if *on_sale {
                        l.insert(0, Span::styled("SALE ", Style::default().fg(Color::LightGreen)));
                    }
                    l
                }
                ShopEntryInfo::Relic(r) => relic_row(g, *r).spans,
                ShopEntryInfo::Potion(p) => potion_row(g, *p).spans,
                ShopEntryInfo::CardRemoval => vec![Span::styled(text::item_label(g, item), bold())],
            };
            if !*affordable {
                for s in rest.iter_mut() {
                    s.style = dim();
                }
            }
            let mut spans = vec![price];
            spans.append(&mut rest);
            Line::from(spans)
        }
        ChoiceItem::RestOption(o) => {
            let (name, desc) = text::rest_option(g, *o);
            let mut spans = vec![Span::styled(name, bold()), Span::raw("  ")];
            spans.extend(desc.into_iter().map(|(t, st)| Span::styled(t.replace('\n', " "), st)));
            Line::from(spans)
        }
        ChoiceItem::EventOption { key, locked, relic, text: own } => {
            let (title, desc) = text::event_option(g, key, *relic, own);
            let mut spans = vec![Span::styled(title, if *locked { dim() } else { bold() }), Span::raw("  ")];
            spans.extend(desc.into_iter().map(|(t, st)| Span::styled(t.replace('\n', " "), if *locked { dim() } else { st })));
            if *locked {
                spans.push(Span::styled("  (locked)", dim()));
            }
            Line::from(spans)
        }
        _ => plain_line(text::item_label(g, item), bold()),
    }
}

pub fn item_detail(sim: &Sim, item: &ChoiceItem, width: usize) -> Vec<Line<'static>> {
    let g = &sim.g;
    match item {
        ChoiceItem::Card(c) => card_detail(g, *c, None, false, width),
        ChoiceItem::Relic(r) => relic_detail(g, *r, width),
        ChoiceItem::Potion(p) => potion_detail(g, *p, width),
        ChoiceItem::CardPack(cards) => {
            let mut out = vec![plain_line(text::item_label(g, item), bold()), Line::default()];
            for c in cards.iter().filter(|c| card_valid(g, **c)) {
                out.push(Line::from(card_header(g, *c, None)));
            }
            out
        }
        ChoiceItem::ShopEntry { entry, cost, affordable } => {
            let mut out = match entry {
                ShopEntryInfo::Card { card, .. } => card_detail(g, *card, None, false, width),
                ShopEntryInfo::Relic(r) => relic_detail(g, *r, width),
                ShopEntryInfo::Potion(p) => potion_detail(g, *p, width),
                ShopEntryInfo::CardRemoval => {
                    let mut o = vec![plain_line(text::item_label(g, item), bold()), Line::default()];
                    let inc = if g.has_ascension(Ascension::Inflation) { 50 } else { 25 };
                    push_wrapped(&mut o, &fmt::format(loc::raw("merchant_room", "MERCHANT.cardRemovalService.description"), &fmt::Vars::new().int("Amount", inc), Style::default()), width);
                    o
                }
            };
            out.push(Line::default());
            out.push(price_line(*cost, *affordable));
            out
        }
        ChoiceItem::RestOption(o) => {
            let (name, desc) = text::rest_option(g, *o);
            let mut out = vec![plain_line(name, bold()), Line::default()];
            push_wrapped(&mut out, &desc, width);
            out
        }
        // An option that is just a relic (an ancient's offer) is described by the relic alone.
        ChoiceItem::EventOption { key, locked, relic: Some(r), text: own } if !text::event_option_has_text(key) => {
            let mut out = relic_detail_offer(g, *r, own.relic_state, width);
            if *locked {
                out.insert(1, plain_line("Locked", Style::default().fg(Color::LightRed)));
            }
            out
        }
        ChoiceItem::EventOption { key, locked, relic, text: own } => {
            let (title, desc) = text::event_option(g, key, *relic, own);
            let mut out = vec![plain_line(title, bold())];
            if *locked {
                out.push(plain_line("Locked", Style::default().fg(Color::LightRed)));
            }
            out.push(Line::default());
            push_wrapped(&mut out, &desc, width);
            if let Some(r) = relic {
                out.push(Line::default());
                out.extend(relic_detail_with(g, *r, own.relic_state, width));
            }
            out
        }
        ChoiceItem::Linked => {
            let mut out = vec![plain_line(text::item_label(g, item), bold()), Line::default()];
            push_wrapped(&mut out, &fmt::format(loc::raw("static_hover_tips", "LINKED_REWARDS.description"), &fmt::Vars::new(), Style::default()), width);
            out
        }
        _ => vec![plain_line(text::item_label(g, item), bold())],
    }
}

/// One-line row for any entry.
pub fn thing_row(sim: &Sim, thing: &Thing, playable: Option<bool>) -> Line<'static> {
    let g = &sim.g;
    match thing {
        Thing::Card(c) => card_row(g, *c, playable, None),
        Thing::Bundle(cards) => {
            let names: Vec<String> = cards.iter().filter(|c| card_valid(g, **c)).map(|c| text::card_name(g, *c)).collect();
            Line::from(vec![Span::styled(format!("Pack of {}: ", names.len()), dim()), Span::styled(names.join(", "), bold())])
        }
        Thing::Relic(r) => relic_row(g, *r),
        Thing::Potion(p) => potion_row(g, *p),
        Thing::Creature(c) => plain_line(if c.idx() < g.creatures.len() { text::creature_name(g, *c) } else { "?".into() }, bold()),
        Thing::MapNode(c) => {
            let ty = g.run.as_deref().and_then(|r| r.map.as_ref()).and_then(|m| m.get_point(c.col, c.row).map(|p| m.p(p).ty)).unwrap_or(MapPointType::Unknown);
            plain_line(text::point_type_name(ty), bold())
        }
        Thing::Item(i) => match sim.pending_choice().and_then(|(req, _)| req.items.get(*i)) {
            Some(item) => item_row(sim, item),
            None => plain_line(format!("Option {}", i + 1), bold()),
        },
        Thing::Cell { x, y } => plain_line(format!("Cell {},{}", x + 1, y + 1), bold()),
        Thing::Button(s) => plain_line(s.clone(), bold()),
    }
}

/// Full description of any entry, wrapped to `width`.
pub fn thing_detail(sim: &Sim, thing: &Thing, target: Option<CreatureId>, width: usize) -> Vec<Line<'static>> {
    let g = &sim.g;
    let width = width.max(8);
    match thing {
        Thing::Card(c) => {
            let upgrade = sim.pending_choice().is_some_and(|(req, _)| {
                matches!(req.kind, SelectKind::DeckForUpgrade | SelectKind::HandForUpgrade) || req.prompt == sts2::core::exec::Prompt::Upgrade
            });
            card_detail(g, *c, target, upgrade, width)
        }
        Thing::Bundle(cards) => {
            let mut out = Vec::new();
            for c in cards.iter().filter(|c| card_valid(g, **c)) {
                out.push(Line::from(card_header(g, *c, None)));
                push_wrapped(&mut out, &text::card_desc(g, *c, None), width);
                out.push(Line::default());
            }
            out
        }
        Thing::Relic(r) => relic_detail(g, *r, width),
        Thing::Potion(p) => potion_detail(g, *p, width),
        Thing::Creature(c) => creature_detail(g, *c, width),
        Thing::MapNode(c) => {
            let ty = g.run.as_deref().and_then(|r| r.map.as_ref()).and_then(|m| m.get_point(c.col, c.row).map(|p| m.p(p).ty)).unwrap_or(MapPointType::Unknown);
            let mut out = vec![plain_line(text::point_type_name(ty), bold()), plain_line(format!("Floor {}", c.row + 1), dim()), Line::default()];
            push_wrapped(&mut out, &fmt::format(point_desc(ty), &fmt::Vars::new(), Style::default()), width);
            out
        }
        Thing::Item(i) => match sim.pending_choice().and_then(|(req, _)| req.items.get(*i)) {
            Some(item) => item_detail(sim, item, width),
            None => Vec::new(),
        },
        Thing::Cell { x, y } => {
            let mut out = vec![plain_line(format!("Column {}, row {}", x + 1, y + 1), bold())];
            if let Some(sphere) = sim.pending_choice().and_then(|(req, _)| text::sphere_of(req)) {
                let c = sphere.cell(*x as usize, *y as usize).unwrap_or(BoardCell::Hidden);
                let (_, name, color) = text::sphere_symbol(c);
                out.push(plain_line(name, Style::default().fg(color)));
                if c == BoardCell::Hidden {
                    let tool = if sphere.tool == BoardTool::Big { "Big Divination uncovers this cell and the 8 around it." } else { "Small Divination uncovers this cell." };
                    out.push(Line::default());
                    push_wrapped(&mut out, &[(tool.to_string(), Style::default())], width);
                }
            }
            out
        }
        Thing::Button(s) => vec![plain_line(s.clone(), bold())],
    }
}
