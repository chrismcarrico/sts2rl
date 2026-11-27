//! Names and descriptions of game entities, localized and formatted for the terminal.

use ratatui::style::{Color, Modifier, Style};
use sts2::core::dotnet::Dec;
use sts2::core::exec::{Board, BoardCell, BoardItem, ChoiceItem, ChoiceRequest, LogEvent, OptionText, Prompt, SelectKind, VarValue};
use sts2::core::map::MapPointType;
use sts2::core::monster::Intent;
use sts2::core::run::rest::RestOption;
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::run::types::CardRewardAlt;
use sts2::core::view::{self, IntentView, TextVar};
use sts2::*;

use crate::fmt::{self, Seg, Val, Vars};
use crate::loc;

pub fn dec(d: Dec) -> f64 {
    d.to_f64()
}

fn title_or(table: &str, key: &str, generated: &str, slug: &str) -> String {
    match loc::get(table, key) {
        Some(s) if !s.is_empty() => fmt::format_plain(s, &Vars::new()),
        _ if !generated.is_empty() => generated.to_string(),
        _ => loc::humanize(slug),
    }
}

fn base_vars(character: CharacterId) -> Vars {
    Vars::new()
        .text("energyPrefix", character.name().to_lowercase())
        .text("singleStarIcon", "[img]star_icon.png[/img]")
        .flag("IsMultiplayer", false)
        .int("PlayerCount", 1)
}

fn def_vars(vars: &mut Vars, defs: &[VarDef]) {
    for v in defs {
        vars.set(v.key.name(), Val::num(dec(v.base)));
    }
}

/// Fills in a model's text variables (`StringVar`s, extra description arguments).
fn text_vars(vars: &mut Vars, g: &Game, list: Vec<(&'static str, TextVar)>) {
    for (key, v) in list {
        let val = match v {
            TextVar::Flag(b) => Val::Bool(b),
            TextVar::Card(c) => Val::Str(card_title(c)),
            TextVar::Cards(cards) => Val::Str(cards.iter().map(|c| card_name(g, *c)).collect::<Vec<_>>().join(", ")),
            TextVar::Relic(r) => Val::Str(relic_name(r)),
            TextVar::Enchantment(e) => Val::Str(enchantment_name(e)),
            TextVar::Affliction(a) => Val::Str(affliction_name(a)),
            TextVar::Character(c) => Val::Str(character_name(c)),
            TextVar::Creature(c) => Val::Str(if c.idx() < g.creatures.len() { creature_name(g, c) } else { String::new() }),
            TextVar::Int(n) => Val::int(n as i64),
            TextVar::Empty => Val::Str(String::new()),
        };
        vars.set(key, val);
    }
}

// ------------------------------------------------------------------ cards

pub fn card_title(id: CardId) -> String {
    title_or("cards", &format!("{}.title", id.slug()), id.title(), id.slug())
}

pub fn card_name(g: &Game, card: CardUid) -> String {
    let c = g.card(card);
    let mut s = card_title(c.id);
    match c.upgrade {
        0 => {}
        1 => s.push('+'),
        n => s.push_str(&format!("+{n}")),
    }
    s
}

pub fn card_type_name(t: CardType) -> &'static str {
    match t {
        CardType::None => "None",
        CardType::Attack => "Attack",
        CardType::Skill => "Skill",
        CardType::Power => "Power",
        CardType::Status => "Status",
        CardType::Curse => "Curse",
        CardType::Quest => "Quest",
    }
}

pub fn rarity_name(r: CardRarity) -> &'static str {
    match r {
        CardRarity::None => "",
        CardRarity::Basic => "Basic",
        CardRarity::Common => "Common",
        CardRarity::Uncommon => "Uncommon",
        CardRarity::Rare => "Rare",
        CardRarity::Ancient => "Ancient",
        CardRarity::Event => "Event",
        CardRarity::Token => "Token",
        CardRarity::Status => "Status",
        CardRarity::Curse => "Curse",
        CardRarity::Quest => "Quest",
    }
}

pub fn card_type_color(t: CardType) -> Color {
    match t {
        CardType::Attack => Color::LightRed,
        CardType::Skill => Color::LightGreen,
        CardType::Power => Color::LightBlue,
        CardType::Status => Color::Gray,
        CardType::Curse => Color::Magenta,
        CardType::Quest => Color::Yellow,
        CardType::None => Color::White,
    }
}

pub fn rarity_color(r: CardRarity) -> Color {
    match r {
        CardRarity::Uncommon => Color::LightCyan,
        CardRarity::Rare | CardRarity::Ancient => Color::Yellow,
        CardRarity::Curse => Color::Magenta,
        CardRarity::Event | CardRarity::Quest => Color::LightGreen,
        _ => Color::White,
    }
}

fn target_type_name(t: TargetType) -> &'static str {
    match t {
        TargetType::None => "None",
        TargetType::Self_ => "Self",
        TargetType::AnyEnemy => "AnyEnemy",
        TargetType::AllEnemies => "AllEnemies",
        TargetType::RandomEnemy => "RandomEnemy",
        TargetType::AnyPlayer => "AnyPlayer",
        TargetType::AnyAlly => "AnyAlly",
        TargetType::AllAllies => "AllAllies",
        TargetType::TargetedNoCreature => "TargetedNoCreature",
        TargetType::Osty => "Osty",
    }
}

/// The cost shown in a card's corner: energy (`X`, a number, or nothing for unplayable
/// cards) followed by a star cost if the card has one.
pub fn card_cost(g: &Game, card: CardUid) -> String {
    let c = g.card(card);
    let mut s = if c.cost.costs_x {
        "X".to_string()
    } else if c.cost.base < 0 {
        String::new()
    } else {
        sts2::core::card::cost(g, card).to_string()
    };
    let stars = sts2::core::card::star_cost_with_modifiers(g, card);
    if c.def().star_x {
        s.push_str(&format!(" X{}", fmt::STAR_ICON));
    } else if stars > 0 {
        s.push_str(&format!(" {stars}{}", fmt::STAR_ICON));
    }
    s.trim().to_string()
}

const KEYWORDS_BEFORE: [(Keywords, &str); 5] = [
    (Keywords::ETHEREAL, "ETHEREAL"),
    (Keywords::SLY, "SLY"),
    (Keywords::RETAIN, "RETAIN"),
    (Keywords::INNATE, "INNATE"),
    (Keywords::UNPLAYABLE, "UNPLAYABLE"),
];
const KEYWORDS_AFTER: [(Keywords, &str); 2] = [(Keywords::EXHAUST, "EXHAUST"), (Keywords::ETERNAL, "ETERNAL")];

fn keyword_text(slug: &str) -> String {
    format!("[gold]{}[/gold]{}", title_or("card_keywords", &format!("{slug}.title"), "", slug), loc::raw("card_keywords", "PERIOD"))
}

fn card_template_vars(g: &Game, card: CardUid, target: Option<CreatureId>) -> Vars {
    let c = g.card(card);
    let mut vars = base_vars(g.players[0].character);
    for v in view::card_vars(g, card, target) {
        vars.set(v.key.name(), Val::Num { value: dec(v.value), base: dec(v.base) });
    }
    let in_combat = sts2::core::dispatch::in_progress(g) && c.pile.is_combat_pile();
    let on_table = matches!(c.pile, PileType::Hand | PileType::Play);
    vars.upgraded = Some(c.is_upgraded());
    text_vars(&mut vars, g, view::card_text_vars(g, card));
    vars.flag("OnTable", on_table)
        .flag("InCombat", in_combat)
        .flag("IsTargeting", target.is_some())
        .text("TargetType", target_type_name(sts2::core::card::target_type(g, card)))
        .text("CardType", card_type_name(c.ty()))
        .flag("GainsBlock", c.def().gains_block)
        .flag("IsOstyAlive", g.is_osty_alive_of(PlayerId::P0))
}

/// `CardModel.GetDescriptionForPile`: the card text with previewed numbers, keyword lines,
/// enchantment and affliction riders. May contain newlines.
pub fn card_desc_markup(g: &Game, card: CardUid, target: Option<CreatureId>) -> String {
    let c = g.card(card);
    let vars = card_template_vars(g, card, target);
    let mut parts: Vec<String> = Vec::new();
    match loc::get("cards", &format!("{}.description", c.id.slug())) {
        Some(tpl) => parts.push(fmt::expand(tpl, &vars)),
        None => parts.push(String::new()),
    }
    if let Some(e) = &c.enchant {
        if let Some(tpl) = loc::get("enchantments", &format!("{}.extraCardText", e.id.slug())) {
            let mut ev = vars.clone().int("Amount", e.amount as i64);
            def_vars_keep(&mut ev, e.id.def().vars);
            parts.push(format!("[purple]{}[/purple]", fmt::expand(tpl, &ev)));
        }
    }
    if let Some(a) = &c.afflict {
        if let Some(tpl) = loc::get("afflictions", &format!("{}.extraCardText", a.id.slug())) {
            parts.push(format!("[purple]{}[/purple]", fmt::expand(tpl, &vars.clone().int("Amount", a.amount as i64))));
        }
    }
    let kw = sts2::core::card::keywords(g, card);
    for (k, slug) in KEYWORDS_BEFORE {
        let has = match k {
            Keywords::SLY => sts2::core::card::is_sly_this_turn(g, card),
            Keywords::RETAIN => sts2::core::card::should_retain_this_turn(g, card),
            _ => kw.contains(k),
        };
        if has {
            parts.insert(0, keyword_text(slug));
        }
    }
    let replays = sts2::core::card::enchanted_replay_count(g, card);
    if replays > 0 {
        parts.push(fmt::expand(loc::raw("static_hover_tips", "REPLAY.extraText"), &Vars::new().int("Times", replays as i64)));
    }
    for (k, slug) in KEYWORDS_AFTER {
        if kw.contains(k) {
            parts.push(keyword_text(slug));
        }
    }
    parts.retain(|p| !p.is_empty());
    parts.join("\n")
}

fn def_vars_keep(vars: &mut Vars, defs: &[VarDef]) {
    for v in defs {
        if vars.get(v.key.name()).is_none() {
            vars.set(v.key.name(), Val::num(dec(v.base)));
        }
    }
}

pub fn card_desc(g: &Game, card: CardUid, target: Option<CreatureId>) -> Vec<Seg> {
    fmt::rich(&card_desc_markup(g, card, target), Style::default())
}

/// Enchantment / affliction badges of a card, e.g. `Sharp 2`.
pub fn card_mods(g: &Game, card: CardUid) -> Vec<String> {
    let c = g.card(card);
    let mut out = Vec::new();
    if let Some(e) = &c.enchant {
        let d = e.id.def();
        let name = enchantment_name(e.id);
        out.push(if d.show_amount { format!("{name} {}", e.amount) } else { name });
    }
    if let Some(a) = &c.afflict {
        let name = affliction_name(a.id);
        out.push(if a.id.def().stackable { format!("{name} {}", a.amount) } else { name });
    }
    out
}

pub fn enchantment_name(id: EnchantmentId) -> String {
    title_or("enchantments", &format!("{}.title", id.slug()), id.title(), id.slug())
}
pub fn enchantment_desc(g: &Game, id: EnchantmentId, amount: i32) -> Vec<Seg> {
    let mut vars = base_vars(g.players[0].character).int("Amount", amount as i64);
    def_vars_keep(&mut vars, id.def().vars);
    fmt::format(loc::raw("enchantments", &format!("{}.description", id.slug())), &vars, Style::default())
}
pub fn affliction_name(id: AfflictionId) -> String {
    title_or("afflictions", &format!("{}.title", id.slug()), id.title(), id.slug())
}
pub fn affliction_desc(g: &Game, id: AfflictionId, amount: i32) -> Vec<Seg> {
    let vars = base_vars(g.players[0].character).int("Amount", amount as i64);
    fmt::format(loc::raw("afflictions", &format!("{}.description", id.slug())), &vars, Style::default())
}

// ------------------------------------------------------------------ relics, potions, powers, orbs

pub fn relic_name(id: RelicId) -> String {
    title_or("relics", &format!("{}.title", id.slug()), id.title(), id.slug())
}

fn relic_vars(g: &Game, id: RelicId) -> Vars {
    let mut vars = base_vars(g.players[0].character);
    def_vars(&mut vars, id.def().vars);
    text_vars(&mut vars, g, view::relic_text_vars(g, PlayerId::P0, id));
    vars
}

/// The vars of a relic on offer whose instance was configured beforehand (an ancient's option).
fn offered_relic_vars(g: &Game, id: RelicId, state: Option<[i32; 6]>) -> Vars {
    let Some(state) = state else { return relic_vars(g, id) };
    let mut vars = base_vars(g.players[0].character);
    def_vars(&mut vars, id.def().vars);
    text_vars(&mut vars, g, view::offered_relic_text_vars(g, id, state));
    vars
}

/// A relic's description as an offer shows it (`eventDescription` when there is one).
pub fn offered_relic_desc(g: &Game, id: RelicId, state: Option<[i32; 6]>) -> Vec<Seg> {
    let tpl = loc::get("relics", &format!("{}.eventDescription", id.slug())).or_else(|| loc::get("relics", &format!("{}.description", id.slug()))).unwrap_or("");
    fmt::format(tpl, &offered_relic_vars(g, id, state), Style::default())
}

/// A relic's description with the slots of a configured instance that is not held yet.
pub fn relic_desc_with(g: &Game, id: RelicId, state: Option<[i32; 6]>) -> Vec<Seg> {
    fmt::format(loc::raw("relics", &format!("{}.description", id.slug())), &offered_relic_vars(g, id, state), Style::default())
}

pub fn relic_desc(g: &Game, id: RelicId) -> Vec<Seg> {
    fmt::format(loc::raw("relics", &format!("{}.description", id.slug())), &relic_vars(g, id), Style::default())
}

pub fn relic_rarity_name(r: RelicRarity) -> &'static str {
    match r {
        RelicRarity::None => "Relic",
        RelicRarity::Starter => "Starter Relic",
        RelicRarity::Common => "Common Relic",
        RelicRarity::Uncommon => "Uncommon Relic",
        RelicRarity::Rare => "Rare Relic",
        RelicRarity::Shop => "Shop Relic",
        RelicRarity::Event => "Event Relic",
        RelicRarity::Ancient => "Ancient Relic",
    }
}

pub fn potion_name(id: PotionId) -> String {
    title_or("potions", &format!("{}.title", id.slug()), id.title(), id.slug())
}

pub fn potion_desc(g: &Game, id: PotionId) -> Vec<Seg> {
    let mut vars = base_vars(g.players[0].character);
    def_vars(&mut vars, id.def().vars);
    fmt::format(loc::raw("potions", &format!("{}.description", id.slug())), &vars, Style::default())
}

pub fn power_name(id: PowerId) -> String {
    title_or("powers", &format!("{}.title", id.slug()), id.title(), id.slug().trim_end_matches("_POWER"))
}

pub fn creature_name(g: &Game, c: CreatureId) -> String {
    let cr = g.creature(c);
    match cr.monster_id() {
        Some(m) => monster_name(m),
        None => character_name(g.players[0].character),
    }
}

pub fn power_desc(g: &Game, p: PowerRef) -> Vec<Seg> {
    let inst = g.power(p);
    let id = inst.id;
    let (amount, _) = view::power_display(g, p);
    let mut vars = base_vars(g.players[0].character)
        .int("Amount", amount as i64)
        .flag("OnPlayer", g.creature(inst.owner).is_player)
        .text("OwnerName", creature_name(g, inst.owner));
    if let Some(a) = inst.applier {
        let n = creature_name(g, a);
        vars = vars.text("ApplierName", n.clone()).text("Applier", n);
    }
    if let Some(t) = inst.target {
        vars = vars.text("TargetName", creature_name(g, t));
    }
    def_vars_keep(&mut vars, id.def().vars);
    text_vars(&mut vars, g, view::power_text_vars(g, p));
    let tpl = loc::get("powers", &format!("{}.smartDescription", id.slug())).or_else(|| loc::get("powers", &format!("{}.description", id.slug()))).unwrap_or("");
    fmt::format(tpl, &vars, Style::default())
}

/// A power's description outside of combat (canonical amount).
pub fn power_desc_static(id: PowerId) -> Vec<Seg> {
    let mut vars = base_vars(CharacterId::Ironclad).int("Amount", 1);
    def_vars(&mut vars, id.def().vars);
    let tpl = loc::get("powers", &format!("{}.description", id.slug())).or_else(|| loc::get("powers", &format!("{}.smartDescription", id.slug()))).unwrap_or("");
    fmt::format(tpl, &vars, Style::default())
}

pub fn orb_name(id: OrbId) -> String {
    title_or("orbs", &format!("{}.title", id.slug()), id.title(), id.slug())
}

pub fn orb_short(id: OrbId) -> (&'static str, Color) {
    match id {
        OrbId::LightningOrb => ("Ltn", Color::Yellow),
        OrbId::FrostOrb => ("Fro", Color::LightCyan),
        OrbId::DarkOrb => ("Drk", Color::Magenta),
        OrbId::PlasmaOrb => ("Pla", Color::Indexed(208)),
        OrbId::GlassOrb => ("Gls", Color::White),
    }
}

pub fn orb_desc(g: &Game, orb: &OrbInst) -> Vec<Seg> {
    let vars = base_vars(g.players[0].character)
        .with("Passive", Val::num(dec(sts2::core::orbs::passive_val(g, orb))))
        .with("Evoke", Val::num(dec(sts2::core::orbs::evoke_val(g, orb))));
    let tpl = loc::get("orbs", &format!("{}.smartDescription", orb.id.slug())).or_else(|| loc::get("orbs", &format!("{}.description", orb.id.slug()))).unwrap_or("");
    fmt::format(tpl, &vars, Style::default())
}

// ------------------------------------------------------------------ creatures

pub fn character_name(id: CharacterId) -> String {
    title_or("characters", &format!("{}.title", id.slug()), id.title(), id.slug())
}

pub fn monster_name(id: MonsterId) -> String {
    title_or("monsters", &format!("{}.name", id.slug()), id.title(), id.slug())
}

pub fn move_name(monster: MonsterId, move_id: &str) -> String {
    let short = move_id.trim_end_matches("_MOVE");
    for cand in [move_id, short] {
        if let Some(s) = loc::get("monsters", &format!("{}.moves.{}.title", monster.slug(), cand)) {
            return fmt::format_plain(s, &Vars::new());
        }
    }
    if move_id == "STUNNED" {
        return "Stunned".to_string();
    }
    loc::humanize(short)
}

pub fn encounter_name(id: EncounterId) -> String {
    title_or("encounters", &format!("{}.title", id.slug()), id.title(), id.slug())
}

pub fn act_name(id: ActId) -> String {
    title_or("acts", &format!("{}.title", id.slug()), id.title(), id.slug())
}

fn intent_slug(i: &Intent) -> &'static str {
    match i {
        Intent::SingleAttack(_) | Intent::MultiAttack(..) => "ATTACK",
        Intent::DeathBlow(_) => "DEATH_BLOW",
        Intent::Buff => "BUFF",
        Intent::Debuff => "DEBUFF",
        Intent::Defend => "DEFEND",
        Intent::Status(_) => "STATUS",
        Intent::Summon => "SUMMON",
        Intent::Stun => "STUN",
        Intent::Sleep => "SLEEP",
        Intent::Hidden => "UNKNOWN",
        Intent::Heal => "HEAL",
        Intent::CardDebuff => "CARD_DEBUFF",
        Intent::Escape => "ESCAPE",
        Intent::Unknown => "UNKNOWN",
    }
}

/// Compact intent label, e.g. `Attack 7x2`, `Buff`, `Status 3`.
pub fn intent_short(v: &IntentView) -> (String, Color) {
    match v.intent {
        Intent::SingleAttack(_) | Intent::DeathBlow(_) => (format!("Attack {}", v.damage.unwrap_or(0)), Color::LightRed),
        Intent::MultiAttack(..) => (format!("Attack {}x{}", v.damage.unwrap_or(0), v.hits.unwrap_or(1)), Color::LightRed),
        Intent::Buff => ("Buff".into(), Color::LightGreen),
        Intent::Debuff => ("Debuff".into(), Color::Magenta),
        Intent::Defend => ("Defend".into(), Color::LightBlue),
        Intent::Status(_) => (format!("Status {}", v.cards.unwrap_or(0)), Color::Magenta),
        Intent::Summon => ("Summon".into(), Color::Yellow),
        Intent::Stun => ("Stunned".into(), Color::Gray),
        Intent::Sleep => ("Sleep".into(), Color::Gray),
        Intent::Hidden | Intent::Unknown => ("Unknown".into(), Color::Gray),
        Intent::Heal => ("Heal".into(), Color::LightGreen),
        Intent::CardDebuff => ("Afflict".into(), Color::Magenta),
        Intent::Escape => ("Escape".into(), Color::Yellow),
    }
}

pub fn intent_desc(v: &IntentView) -> Vec<Seg> {
    let mut vars = Vars::new().flag("IsMultiplayer", false);
    if let Some(d) = v.damage {
        vars = vars.int("Damage", d as i64).int("Repeat", v.hits.unwrap_or(1) as i64);
    }
    if let Some(n) = v.cards {
        vars = vars.int("CardCount", n as i64);
    }
    fmt::format(loc::raw("intents", &format!("{}.description", intent_slug(&v.intent))), &vars, Style::default())
}

// ------------------------------------------------------------------ rooms and choices

pub fn point_type_name(t: MapPointType) -> &'static str {
    match t {
        MapPointType::Unassigned => "Empty",
        MapPointType::Unknown => "Unknown",
        MapPointType::Shop => "Merchant",
        MapPointType::Treasure => "Treasure",
        MapPointType::RestSite => "Rest",
        MapPointType::Monster => "Enemy",
        MapPointType::Elite => "Elite",
        MapPointType::Boss => "Boss",
        MapPointType::Ancient => "Ancient",
    }
}

pub fn point_glyph(t: MapPointType) -> (char, Color) {
    match t {
        MapPointType::Unassigned => ('.', Color::DarkGray),
        MapPointType::Unknown => ('?', Color::LightCyan),
        MapPointType::Shop => ('$', Color::Yellow),
        MapPointType::Treasure => ('T', Color::LightYellow),
        MapPointType::RestSite => ('R', Color::LightGreen),
        MapPointType::Monster => ('M', Color::White),
        MapPointType::Elite => ('E', Color::LightRed),
        MapPointType::Boss => ('B', Color::Red),
        MapPointType::Ancient => ('A', Color::LightMagenta),
    }
}

/// The glyph of a map point: a visited Unknown point shows the room it turned out to be
/// (an event keeps the `?`).
pub fn map_point_glyph(g: &Game, coord: sts2::core::map::MapCoord, ty: MapPointType) -> (char, Color) {
    if ty == MapPointType::Unknown {
        let revealed = match view::visited_room_type(g, coord) {
            Some(RoomType::Monster) => Some(MapPointType::Monster),
            Some(RoomType::Elite) => Some(MapPointType::Elite),
            Some(RoomType::Treasure) => Some(MapPointType::Treasure),
            Some(RoomType::Shop) => Some(MapPointType::Shop),
            Some(RoomType::RestSite) => Some(MapPointType::RestSite),
            _ => None,
        };
        if let Some(t) = revealed {
            return point_glyph(t);
        }
    }
    point_glyph(ty)
}

pub fn room_name(t: RoomType) -> &'static str {
    match t {
        RoomType::Unassigned => "",
        RoomType::Monster => "Enemy",
        RoomType::Elite => "Elite",
        RoomType::Boss => "Boss",
        RoomType::Treasure => "Treasure Room",
        RoomType::Shop => "Shop",
        RoomType::Event => "Event",
        RoomType::RestSite => "Rest Site",
        RoomType::Map => "Map",
    }
}

pub fn event_title(id: EventId) -> String {
    let key = format!("{}.title", id.slug());
    match loc::get("events", &key).or_else(|| loc::get("ancients", &key)) {
        Some(s) if !s.is_empty() => fmt::format_plain(s, &Vars::new()),
        _ if !id.title().is_empty() => id.title().to_string(),
        _ => loc::humanize(id.slug()),
    }
}

/// A string var's value: plain text, or `@<table>:<key>` naming a localization entry.
fn str_var_text(g: &Game, value: &str, vars: &Vars) -> String {
    let Some((table, key)) = value.strip_prefix('@').and_then(|r| r.split_once(':')) else { return value.to_string() };
    let Some(tpl) = loc::get(table, key) else { return loc::humanize(key.rsplit('.').next().unwrap_or(key)) };
    if table == "relics" {
        if let Some(r) = RelicId::ALL.iter().copied().find(|r| key.split('.').next() == Some(r.slug())) {
            return fmt::expand(tpl, &relic_vars(g, r));
        }
    }
    fmt::expand(tpl, vars)
}

fn event_vars(g: &Game) -> Vars {
    let ch = g.players[0].character;
    let mut vars = base_vars(ch).text("character", character_name(ch));
    for p in ["pronounSubject", "pronounObject", "pronounPossessive", "possessiveAdjective"] {
        if let Some(s) = loc::get("characters", &format!("{}.{p}", ch.slug())) {
            vars = vars.text(p, s);
        }
    }
    if let Some(ev) = g.run.as_deref().and_then(|r| r.event.as_ref()) {
        for (k, v) in &ev.vars {
            vars.set(k, Val::num(dec(*v)));
        }
        vars = vars.text("event", event_title(ev.id));
        // String vars may refer to templates that use the numeric ones.
        let base = vars.clone();
        for (k, v) in &ev.str_vars {
            vars.set(k, Val::Str(str_var_text(g, v, &base)));
        }
    }
    vars
}

fn event_lookup(key: &str) -> Option<&'static str> {
    loc::get("events", key).or_else(|| loc::get("ancients", key))
}

/// One line of an ancient's dialogue: who speaks, the text, and the label of the button after it.
pub struct TalkLine {
    pub ancient: bool,
    pub text: &'static str,
    pub next: Option<&'static str>,
}

/// The dialogue an ancient holds with `ch` on a first visit (`<ANCIENT>.talk.<CHARACTER>.0-<line>`),
/// or its line for anyone.
pub fn ancient_dialogue(id: EventId, ch: CharacterId) -> Vec<TalkLine> {
    let line = |who: &str, n: usize| -> Option<TalkLine> {
        for r in ["", "r"] {
            let base = format!("{}.talk.{who}.0-{n}{r}", id.slug());
            for (suffix, ancient) in [("ancient", true), ("char", false)] {
                if let Some(text) = loc::get("ancients", &format!("{base}.{suffix}")) {
                    return Some(TalkLine { ancient, text, next: loc::get("ancients", &format!("{base}.next")) });
                }
            }
        }
        None
    };
    for who in [ch.slug(), "firstVisitEver", "ANY"] {
        let lines: Vec<TalkLine> = (0..).map_while(|n| line(who, n)).collect();
        if !lines.is_empty() {
            return lines;
        }
    }
    Vec::new()
}

/// `<EVENT>.dialogue.<n>`: the engine's key for "the button after dialogue line n".
fn dialogue_line(key: &str) -> Option<usize> {
    let (_, rest) = key.split_once(".dialogue.")?;
    rest.parse().ok()
}

fn talk_markup(id: EventId, l: &TalkLine) -> String {
    if l.ancient {
        format!("[gold]{}[/gold]: {}", event_title(id), l.text)
    } else {
        format!("[aqua]You[/aqua]: {}", l.text)
    }
}

/// The body text of an event page (`ChoiceRequest.page`).
pub fn event_page(g: &Game, key: &str) -> Vec<Seg> {
    // A string var that names this very page means the page is shown inside a frame text
    // (the Trial's "You sit in the Chair of Decision-Making...").
    if let Some(ev) = g.run.as_deref().and_then(|r| r.event.as_ref()) {
        let me = format!("@events:{key}");
        if let Some((var, _)) = ev.str_vars.iter().find(|(_, v)| *v == me) {
            let frame = ev.id.slug().to_string() + "." + &var[..1].to_lowercase() + &var[1..];
            let frame = if var == "TrialStory" { format!("{}.trialFormat", ev.id.slug()) } else { frame };
            if let Some(tpl) = loc::get("events", &frame) {
                return fmt::format(tpl, &event_vars(g), Style::default());
            }
        }
    }
    if let Some(tpl) = event_lookup(key).filter(|s| !s.is_empty() && *s != "Placeholder") {
        return fmt::format(tpl, &event_vars(g), Style::default());
    }
    let Some(ev) = g.run.as_deref().and_then(|r| r.event.as_ref()) else { return Vec::new() };
    if ev.id == EventId::FakeMerchant {
        return fmt::format(loc::raw("events", "FAKE_MERCHANT.talk.welcome.line1"), &Vars::new(), Style::default());
    }
    // Ancients have no page text of their own: show the epithet and what they say.
    if ev.id.is_ancient() {
        let mut parts = Vec::new();
        match loc::get("ancients", &format!("{}.epithet", ev.id.slug())).filter(|e| !e.is_empty()) {
            Some(e) => parts.push(format!("[gold]{}[/gold], [i]{}[/i]", event_title(ev.id), e)),
            None => parts.push(format!("[gold]{}[/gold]", event_title(ev.id))),
        }
        for l in ancient_dialogue(ev.id, g.players[0].character) {
            parts.push(talk_markup(ev.id, &l));
        }
        return fmt::format(&parts.join("\n"), &event_vars(g), Style::default());
    }
    Vec::new()
}

/// The page text of a pending event choice. Dialogue pages (the Architect) show the conversation
/// up to the line the offered button follows.
pub fn event_page_for(g: &Game, req: &ChoiceRequest) -> Vec<Seg> {
    let key = req.page.as_deref().unwrap_or("");
    let Some(ev) = g.run.as_deref().and_then(|r| r.event.as_ref()) else { return event_page(g, key) };
    let line = req.items.iter().find_map(|i| match i {
        ChoiceItem::EventOption { key, .. } => dialogue_line(key),
        _ => None,
    });
    let lines = ancient_dialogue(ev.id, g.players[0].character);
    let upto = match line {
        Some(n) => n + 1,
        // The page after the last dialogue button shows the whole conversation.
        None if key.starts_with("PROCEED") => lines.len(),
        None => return event_page(g, key),
    };
    let parts: Vec<String> = lines.iter().take(upto).map(|l| talk_markup(ev.id, l)).collect();
    if parts.is_empty() {
        return event_page(g, key);
    }
    fmt::format(&parts.join("\n"), &event_vars(g), Style::default())
}

/// The event's vars plus one option's own (`OptionText::title_vars` / `description_vars`).
fn option_vars(g: &Game, base: &Vars, own: &[(String, VarValue)]) -> Vars {
    let mut vars = base.clone();
    for (k, v) in own {
        let val = match v {
            VarValue::Num(d) => Val::num(dec(*d)),
            VarValue::Str(t) => Val::Str(str_var_text(g, t, base)),
        };
        vars.set(k, val);
    }
    vars
}

/// Whether an event option has a title or description entry of its own (a relic option of an
/// ancient has neither: it is the relic).
pub fn event_option_has_text(key: &str) -> bool {
    ["title", "description"].iter().any(|k| event_lookup(&format!("{key}.{k}")).is_some_and(|s| !s.is_empty()))
}

/// Title and description of an event option.
pub fn event_option(g: &Game, key: &str, relic: Option<RelicId>, text: &OptionText) -> (String, Vec<Seg>) {
    let base = event_vars(g);
    let (title_vars, desc_vars) = (option_vars(g, &base, &text.title_vars), option_vars(g, &base, &text.description_vars));
    // A dialogue button is labelled by the line it follows.
    if let (Some(n), Some(ev)) = (dialogue_line(key), g.run.as_deref().and_then(|r| r.event.as_ref())) {
        let label = ancient_dialogue(ev.id, g.players[0].character).get(n).and_then(|l| l.next).unwrap_or_else(|| loc::raw("ancients", "THE_ARCHITECT.CONTINUE"));
        return (if label.is_empty() { "Continue".to_string() } else { fmt::format_plain(label, &title_vars) }, Vec::new());
    }
    let title = event_lookup(&format!("{key}.title")).filter(|s| !s.is_empty()).map(|s| fmt::format_plain(s, &title_vars));
    let desc = event_lookup(&format!("{key}.description")).filter(|s| !s.is_empty()).map(|s| fmt::format(s, &desc_vars, Style::default()));
    match relic {
        Some(r) => (title.unwrap_or_else(|| relic_name(r)), desc.unwrap_or_else(|| offered_relic_desc(g, r, text.relic_state))),
        None => (title.unwrap_or_else(|| loc::humanize(key.rsplit('.').next().unwrap_or(key))), desc.unwrap_or_default()),
    }
}

/// The closing description of the event that has just finished (`event::closing_page`), with its
/// title, while the game is back on the map. `None` when there is nothing to say.
pub fn event_closing(g: &Game) -> Option<(String, Vec<Seg>)> {
    let (id, key) = sts2::core::run::event::closing_page(g)?;
    let tpl = event_lookup(key).filter(|s| !s.is_empty() && *s != "Placeholder")?;
    // The Trial's verdict is shown inside its frame text, like its case pages.
    let segs = event_page(g, key);
    let segs = if segs.is_empty() { fmt::format(tpl, &event_vars(g), Style::default()) } else { segs };
    (!fmt::plain_text(&segs).trim().is_empty()).then(|| (event_title(id), segs))
}

pub fn rest_option(g: &Game, o: RestOption) -> (String, Vec<Seg>) {
    let slug = match o {
        RestOption::Heal => "HEAL",
        RestOption::Smith { .. } => "SMITH",
        RestOption::Lift => "LIFT",
        RestOption::Dig => "DIG",
        RestOption::Cook => "COOK",
        RestOption::Kindle => "KINDLE",
        RestOption::Clone => "CLONE",
        RestOption::Hatch => "HATCH",
    };
    // The numbers are the engine's (`rest::option_text_vars`); the names are text.
    let mut vars = Vars::new();
    for (k, v) in sts2::core::run::rest::option_text_vars(g, PlayerId::P0, o) {
        vars.set(k, Val::int(v.max(0) as i64));
    }
    let vars = match o {
        RestOption::Heal => vars.text("ExtraText", ""),
        RestOption::Kindle => vars.text("RelicName", relic_name(RelicId::PumpkinCandle)),
        RestOption::Clone => vars.text("EnchantmentName", enchantment_name(EnchantmentId::Clone)),
        _ => vars,
    };
    let name = loc::get("rest_site_ui", &format!("OPTION_{slug}.name")).map(|s| s.to_string()).unwrap_or_else(|| loc::humanize(slug));
    let desc = fmt::format(loc::raw("rest_site_ui", &format!("OPTION_{slug}.description")), &vars, Style::default());
    (name, desc)
}

pub fn card_reward_alt(a: &CardRewardAlt) -> String {
    match a {
        CardRewardAlt::Skip => loc::raw("card_reward_ui", "OPTION_SKIP.name").to_string(),
        CardRewardAlt::Reroll => loc::raw("card_reward_ui", "OPTION_REROLL.name").to_string(),
        CardRewardAlt::Custom { owner, .. } => relic_name(*owner),
    }
}

/// A one-line label for a non-card choice item.
pub fn item_label(g: &Game, item: &ChoiceItem) -> String {
    match item {
        ChoiceItem::Card(c) => card_name(g, *c),
        ChoiceItem::CardPack(_) => loc::raw("gameplay_ui", "COMBAT_REWARD_ADD_CARD").to_string(),
        ChoiceItem::Relic(r) => relic_name(*r),
        ChoiceItem::Potion(p) => potion_name(*p),
        ChoiceItem::Gold(n) => fmt::format_plain(loc::raw("gameplay_ui", "COMBAT_REWARD_GOLD"), &Vars::new().int("gold", *n as i64)),
        ChoiceItem::RemoveCard => loc::raw("gameplay_ui", "COMBAT_REWARD_CARD_REMOVAL").to_string(),
        ChoiceItem::Linked => loc::raw("gameplay_ui", "COMBAT_REWARD_LINKED").to_string(),
        ChoiceItem::CardRewardAlt(a) => card_reward_alt(a),
        ChoiceItem::ShopEntry { entry, .. } => match entry {
            ShopEntryInfo::Card { card, .. } => card_name(g, *card),
            ShopEntryInfo::Relic(r) => relic_name(*r),
            ShopEntryInfo::Potion(p) => potion_name(*p),
            ShopEntryInfo::CardRemoval => loc::raw("merchant_room", "MERCHANT.cardRemovalService.title").to_string(),
        },
        ChoiceItem::RestOption(o) => rest_option(g, *o).0,
        ChoiceItem::EventOption { key, relic, text, .. } => event_option(g, key, *relic, text).0,
        ChoiceItem::Text(s) => text_label(s),
        ChoiceItem::Cell { x, y } => format!("Cell {},{}", x + 1, y + 1),
    }
}

/// The label of a free-text option: a localization key shows its entry, anything else itself.
pub fn text_label(s: &str) -> String {
    let known = match s {
        "CRYSTAL_SPHERE.minigame.TOOL_SMALL" => Some("CRYSTAL_SPHERE.button.DIVINATION_LABEL_SMALL"),
        "CRYSTAL_SPHERE.minigame.TOOL_BIG" => Some("CRYSTAL_SPHERE.button.DIVINATION_LABEL_BIG"),
        _ => None,
    };
    let found = known.and_then(event_lookup).or_else(|| event_lookup(&format!("{s}.title"))).or_else(|| event_lookup(s)).or_else(|| loc::get("gameplay_ui", s));
    if let Some(tpl) = found.filter(|t| !t.is_empty()) {
        return fmt::format_plain(tpl, &Vars::new());
    }
    let is_key = !s.is_empty() && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '_' | '.')) && s.chars().any(|c| c.is_ascii_uppercase());
    if is_key {
        return loc::humanize(s.rsplit('.').next().unwrap_or(s));
    }
    fmt::format_plain(s, &Vars::new())
}

/// The name of the model that raised a choice.
pub fn source_name(g: &Game, src: ModelRef) -> Option<String> {
    match src {
        ModelRef::Card(c) | ModelRef::Affliction(c) | ModelRef::Enchantment(c) => (c.idx() < g.cards.len()).then(|| card_name(g, c)),
        ModelRef::Relic(r) => g.relic(r).map(|r| relic_name(r.id)),
        ModelRef::Potion(p) => g.players[0].potions.iter().flatten().find(|x| x.uid == p).map(|x| potion_name(x.id)),
        ModelRef::Power(p) => g.combat.as_deref().and_then(|c| c.powers.get(p.uid.idx())).map(|p| power_name(p.id)),
        _ => None,
    }
}

/// The header of a choice screen.
pub fn choice_title(g: &Game, req: &ChoiceRequest) -> String {
    let ui = |k: &str| loc::raw("gameplay_ui", k).to_string();
    // Index choices raised by a relic, card or potion are titled after it.
    let from = |base: String| match req.source.and_then(|s| source_name(g, s)) {
        Some(n) => format!("{n}: {base}"),
        None => base,
    };
    if is_fake_merchant(req) {
        return event_title(EventId::FakeMerchant);
    }
    if sphere_of(req).is_some() {
        return event_title(EventId::CrystalSphere);
    }
    match req.kind {
        SelectKind::Rewards => ui("COMBAT_REWARD_HEADER_LOOT"),
        SelectKind::CardReward | SelectKind::ChooseACard => ui("CHOOSE_CARD_HEADER"),
        SelectKind::ChooseABundle => from(ui("CHOOSE_A_PACK")),
        SelectKind::ChooseARelic => from(ui("CHOOSE_RELIC_HEADER")),
        SelectKind::Shop => loc::raw("map", "LEGEND_MERCHANT.title").to_string(),
        SelectKind::RestSite => loc::raw("rest_site_ui", "PROMPT").to_string(),
        SelectKind::Treasure => ui("TREASURE_BANNER"),
        SelectKind::Event => g.run.as_deref().and_then(|r| r.event.as_ref()).map(|e| event_title(e.id)).unwrap_or_else(|| "Event".into()),
        SelectKind::DiscardPotion => "Potion slots are full: discard a potion".to_string(),
        SelectKind::Options => match g.run.as_deref().and_then(|r| r.event.as_ref()) {
            Some(e) if req.source.is_none() => event_title(e.id),
            _ => from("Choose an option".to_string()),
        },
        SelectKind::Hand | SelectKind::HandForDiscard | SelectKind::HandForUpgrade => pile_name(PileType::Hand).to_string(),
        SelectKind::CombatPile => pile_name(req.pile).to_string(),
        SelectKind::DeckForUpgrade | SelectKind::DeckForTransformation | SelectKind::DeckForEnchantment | SelectKind::DeckForRemoval | SelectKind::DeckGeneric => pile_name(PileType::Deck).to_string(),
        SelectKind::SimpleGrid | SelectKind::SimpleGridForRewards => "Cards".to_string(),
    }
}

fn source_prompt(g: &Game, src: ModelRef) -> Option<&'static str> {
    match src {
        ModelRef::Card(c) | ModelRef::Affliction(c) | ModelRef::Enchantment(c) => loc::get("cards", &format!("{}.selectionScreenPrompt", g.card(c).id.slug())),
        ModelRef::Relic(r) => g.relic(r).and_then(|r| loc::get("relics", &format!("{}.selectionScreenPrompt", r.id.slug()))),
        ModelRef::Potion(p) => {
            let id = g.players[0].potions.iter().flatten().find(|x| x.uid == p).map(|x| x.id)?;
            loc::get("potions", &format!("{}.selectionScreenPrompt", id.slug()))
        }
        ModelRef::Power(p) => g.combat.as_deref().and_then(|c| c.powers.get(p.uid.idx())).and_then(|p| loc::get("powers", &format!("{}.selectionScreenPrompt", p.id.slug()))),
        _ => None,
    }
}

/// The description variables of the model that raised a choice: its own prompt may use them
/// (Purity's "Choose up to {Cards} cards").
fn source_vars(g: &Game, src: ModelRef) -> Vars {
    match src {
        ModelRef::Card(c) | ModelRef::Affliction(c) | ModelRef::Enchantment(c) if c.idx() < g.cards.len() => card_template_vars(g, c, None),
        ModelRef::Relic(r) => g.relic(r).map(|r| relic_vars(g, r.id)).unwrap_or_default(),
        ModelRef::Potion(p) => {
            let mut vars = base_vars(g.players[0].character);
            if let Some(x) = g.players[0].potions.iter().flatten().find(|x| x.uid == p) {
                def_vars(&mut vars, x.id.def().vars);
            }
            vars
        }
        ModelRef::Power(p) => {
            let mut vars = base_vars(g.players[0].character);
            if let Some(inst) = g.combat.as_deref().and_then(|c| c.powers.get(p.uid.idx())) {
                def_vars(&mut vars, inst.id.def().vars);
            }
            vars
        }
        _ => Vars::new(),
    }
}

/// The instruction line of a card selection ("Choose 2 cards to Discard.").
pub fn choice_prompt(g: &Game, req: &ChoiceRequest) -> Vec<Seg> {
    let vars = match (req.prompt, req.source) {
        (Prompt::None | Prompt::Source, Some(src)) => source_vars(g, src),
        _ => Vars::new(),
    }
    .int("Amount", req.max as i64);
    let key = match req.prompt {
        Prompt::Exhaust => Some("TO_EXHAUST"),
        Prompt::Discard => Some("TO_DISCARD"),
        Prompt::Upgrade => Some("TO_UPGRADE"),
        Prompt::Transform => Some("TO_TRANSFORM"),
        Prompt::Remove => Some("TO_REMOVE"),
        Prompt::Enchant => Some("TO_ENCHANT"),
        Prompt::None | Prompt::Source => None,
    };
    let tpl: Option<&str> = match key {
        Some(k) => loc::get("card_selection", k),
        None => req.source.and_then(|s| source_prompt(g, s)),
    };
    let mut segs = match tpl {
        Some(t) => fmt::format(t, &vars, Style::default()),
        None => {
            let what = if req.kind == SelectKind::ChooseABundle { "pack" } else { "card" };
            let text = if req.max <= 1 { format!("Choose a {what}.") } else { format!("Choose up to {} {what}s.", req.max) };
            vec![(text, Style::default())]
        }
    };
    if req.min != req.max {
        let range = if req.max as usize >= req.cards.len().max(1) && req.min == 0 { " (any number)".to_string() } else { format!(" ({}-{})", req.min, req.max) };
        segs.push((range, Style::default().add_modifier(Modifier::DIM)));
    }
    segs
}

/// Whether a shop choice is the Fake Merchant's relic table.
pub fn is_fake_merchant(req: &ChoiceRequest) -> bool {
    req.kind == SelectKind::Shop && req.page.as_deref() == Some("FAKE_MERCHANT")
}

/// The Crystal Sphere's board, when `req` is its minigame screen (`ChoiceRequest::board`).
pub fn sphere_of(req: &ChoiceRequest) -> Option<&Board> {
    req.board.as_deref().filter(|b| req.kind == SelectKind::Options && b.width > 0 && b.cells.len() == b.width as usize * b.height as usize)
}

/// How a cell of the Crystal Sphere's board is drawn and what it stands for.
pub fn sphere_symbol(c: BoardCell) -> (char, &'static str, Color) {
    match c {
        BoardCell::Hidden => ('#', "Fog", Color::DarkGray),
        BoardCell::Empty => ('.', "Nothing", Color::Gray),
        BoardCell::Item(i) => match i {
            BoardItem::Relic => ('R', "Relic", Color::Yellow),
            BoardItem::RarePotion => ('O', "Rare Potion", Color::LightCyan),
            BoardItem::Potion => ('o', "Potion", Color::Cyan),
            BoardItem::RareCardReward => ('3', "Rare card reward", Color::LightYellow),
            BoardItem::UncommonCardReward => ('2', "Uncommon card reward", Color::LightBlue),
            BoardItem::CommonCardReward => ('1', "Common card reward", Color::White),
            BoardItem::Curse => ('X', "Curse", Color::LightRed),
            BoardItem::BigGold => ('G', "Gold (large)", Color::Yellow),
            BoardItem::Gold => ('g', "Gold", Color::Yellow),
        },
    }
}

/// Every item kind of the Crystal Sphere, for its legend.
pub const SPHERE_ITEMS: [BoardItem; 9] = [
    BoardItem::Relic,
    BoardItem::RarePotion,
    BoardItem::Potion,
    BoardItem::RareCardReward,
    BoardItem::UncommonCardReward,
    BoardItem::CommonCardReward,
    BoardItem::BigGold,
    BoardItem::Gold,
    BoardItem::Curse,
];

pub fn pile_name(p: PileType) -> &'static str {
    match p {
        PileType::Draw => "Draw Pile",
        PileType::Hand => "Hand",
        PileType::Discard => "Discard Pile",
        PileType::Exhaust => "Exhausted Cards",
        PileType::Play => "Play",
        PileType::Deck => "Deck",
        PileType::None => "",
    }
}

// ------------------------------------------------------------------ combat log

/// Which monster each creature slot holds, remembered so that the log can still name creatures
/// that have left combat by the time their events are read.
#[derive(Clone, Debug, Default)]
pub struct Names {
    monsters: std::collections::HashMap<u32, MonsterId>,
}

impl Names {
    /// Records every creature currently in the game.
    pub fn observe(&mut self, g: &Game) {
        for (i, cr) in g.creatures.iter().enumerate().skip(1) {
            if let Some(m) = cr.monster_id() {
                self.monsters.insert(i as u32, m);
            }
        }
    }

    fn monster(&self, g: &Game, c: CreatureId) -> Option<MonsterId> {
        self.monsters.get(&(c.idx() as u32)).copied().or_else(|| g.creatures.get(c.idx()).and_then(|cr| cr.monster_id()))
    }

    pub fn name(&self, g: &Game, c: CreatureId) -> String {
        if c == CreatureId::PLAYER {
            return character_name(g.players[0].character);
        }
        match self.monster(g, c) {
            Some(m) => monster_name(m),
            None => "?".to_string(),
        }
    }
}

/// One line of the combat log for `ev`, or `None` for events not worth a line. Events must be
/// passed in the order they happened: `names` follows creatures entering combat.
pub fn log_line(g: &Game, names: &mut Names, ev: &LogEvent) -> Option<Vec<Seg>> {
    let st = Style::default();
    match ev {
        // Creature slots are reused from one combat to the next.
        LogEvent::CombatStarted => {
            names.monsters.clear();
            names.observe(g);
        }
        LogEvent::CreatureAdded { creature, monster } => match monster {
            Some(m) => {
                names.monsters.insert(creature.idx() as u32, *m);
            }
            None => {
                names.monsters.remove(&(creature.idx() as u32));
            }
        },
        _ => {}
    }
    let names = &*names;
    let name = |c: CreatureId| names.name(g, c);
    let s = |text: String, color: Color| -> Option<Vec<Seg>> { Some(vec![(text, st.fg(color))]) };
    match ev {
        LogEvent::CardPlayed { id, target, .. } => {
            let t = target.map(|t| format!(" on {}", name(t))).unwrap_or_default();
            s(format!("You play {}{t}", card_title(*id)), Color::White)
        }
        LogEvent::Damage { target, blocked, unblocked, killed, .. } => {
            let mut text = format!("{} takes {unblocked}", name(*target));
            if *blocked > 0 {
                text.push_str(&format!(" ({blocked} blocked)"));
            }
            if *killed {
                text.push_str(" and dies");
            }
            s(text, if *target == CreatureId::PLAYER { Color::LightRed } else { Color::Yellow })
        }
        LogEvent::BlockGained { target, amount } => s(format!("{} gains {amount} Block", name(*target)), Color::LightBlue),
        LogEvent::Healed { target, amount } if *amount > 0 => s(format!("{} heals {amount}", name(*target)), Color::LightGreen),
        LogEvent::PowerChanged { target, power, amount, total } => {
            let sign = if *amount >= 0 { "+" } else { "" };
            s(format!("{}: {} {sign}{amount} ({total})", name(*target), power_name(*power)), Color::Magenta)
        }
        LogEvent::PowerRemoved { target, power } => s(format!("{}: {} ends", name(*target), power_name(*power)), Color::DarkGray),
        LogEvent::CreatureAdded { creature, .. } => s(format!("{} appears", name(*creature)), Color::Gray),
        // The event names the monster and its move, so the line does not need the creature alive.
        LogEvent::MonsterMove { monster, move_id, .. } => {
            if move_id == "STUNNED" {
                s(format!("{} is stunned", monster_name(*monster)), Color::LightRed)
            } else {
                s(format!("{} uses {}", monster_name(*monster), move_name(*monster, move_id)), Color::LightRed)
            }
        }
        LogEvent::MaxHpChanged { target, delta } if *target == CreatureId::PLAYER && *delta != 0 => {
            s(format!("Max HP {}{delta}", if *delta > 0 { "+" } else { "" }), if *delta > 0 { Color::LightGreen } else { Color::LightRed })
        }
        // A card that came from nowhere was created; the card must still be where the event put it
        // (its slot may have been reused since).
        LogEvent::CardMoved { card, from, to } if card.idx() < g.cards.len() && g.card(*card).live && g.card(*card).pile == *to => match (from, to) {
            (PileType::None, PileType::Deck) => s(format!("{} added to your Deck", card_name(g, *card)), Color::White),
            (PileType::None, to) if !pile_name(*to).is_empty() => s(format!("{} added to {}", card_name(g, *card), pile_name(*to)), Color::Gray),
            (_, PileType::Exhaust) => s(format!("{} is exhausted", card_name(g, *card)), Color::DarkGray),
            _ => None,
        },
        LogEvent::OrbChanneled { orb } => s(format!("You channel {}", orb_name(*orb)), orb_short(*orb).1),
        LogEvent::OrbEvoked { orb } => s(format!("{} is evoked", orb_name(*orb)), orb_short(*orb).1),
        LogEvent::Shuffled => s("Deck shuffled".to_string(), Color::DarkGray),
        LogEvent::GoldChanged { delta } if *delta != 0 => s(format!("Gold {}{delta}", if *delta > 0 { "+" } else { "" }), Color::Yellow),
        LogEvent::TurnStarted { side, round } => match side {
            CombatSide::Player => s(format!("-- Turn {round} --"), Color::Cyan),
            _ => s("-- Enemy turn --".to_string(), Color::Cyan),
        },
        LogEvent::CombatStarted => s("== Battle Start ==".to_string(), Color::Cyan),
        LogEvent::CombatEnded { victory } => s(if *victory { "== Victory ==".to_string() } else { "== Defeat ==".to_string() }, Color::Cyan),
        LogEvent::PotionUsed { potion } => s(format!("You use {}", potion_name(*potion)), Color::White),
        LogEvent::RelicObtained { relic } => s(format!("Obtained {}", relic_name(*relic)), Color::Yellow),
        LogEvent::Text(t) => Some(fmt::format(t, &Vars::new(), st)),
        _ => None,
    }
}
