//! Read-only query helpers for user interfaces (the TUI): previewed card numbers, monster
//! intents with their final damage, display orderings. Nothing here mutates the game.

use crate::dispatch::{self as hook, CardPreviewMode, DamageHooks};
use crate::dotnet::Dec;
use crate::gen::*;
use crate::monster::{self, Intent, StateKind, STUNNED};
use crate::registry::{power_b, relic_b};
use crate::state::*;
use crate::types::*;
use crate::vars;

/// One dynamic var of a card as the card face shows it.
#[derive(Clone, Copy)]
pub struct VarView {
    pub key: Var,
    pub kind: VarKind,
    /// The number printed on the card (after Strength, Vulnerable, Dexterity, ... where they apply).
    pub value: Dec,
    /// The number it is compared against for highlighting.
    pub base: Dec,
}

fn has_var(c: &CardInst, key: Var) -> bool {
    c.var_index(key).is_some()
}

/// `CardModel.UpdateDynamicVarPreview`: every dynamic var of `card` with its previewed value
/// against `target` (or against no particular target).
pub fn card_vars(g: &Game, card: CardUid, target: Option<CreatureId>) -> Vec<VarView> {
    let c = g.card(card);
    let def = c.def();
    let mut out = Vec::with_capacity(def.vars.len());
    for (i, v) in def.vars.iter().enumerate() {
        let own = c.vars.get(i).copied().unwrap_or(v.base);
        let calc_ok = has_var(c, Var::CalculationBase)
            && has_var(c, if v.kind == VarKind::CalculatedDamage { Var::ExtraDamage } else { Var::CalculationExtra });
        let (value, base) = match v.kind {
            VarKind::Damage | VarKind::OstyDamage => (vars::preview_damage(g, card, v.key, target), own),
            VarKind::CalculatedDamage if calc_ok => (vars::preview_damage(g, card, v.key, target), vars::calculate(g, card, v.key, target)),
            VarKind::Block => (vars::preview_block(g, card, v.key), own),
            VarKind::CalculatedBlock if calc_ok => (vars::preview_block(g, card, v.key), vars::calculate(g, card, v.key, None)),
            VarKind::Calculated if calc_ok => {
                let x = vars::calculate(g, card, v.key, target);
                (x, x)
            }
            _ => (own, own),
        };
        out.push(VarView { key: v.key, kind: v.kind, value, base });
    }
    out
}

/// One intent of a monster's next move, with attack numbers resolved against the player.
#[derive(Clone, Copy)]
pub struct IntentView {
    pub intent: Intent,
    /// Damage per hit after all modifiers (attacks only).
    pub damage: Option<i32>,
    /// Number of hits (attacks only).
    pub hits: Option<i32>,
    /// `StatusIntent.CardCount` (status intents only).
    pub cards: Option<i32>,
}

/// `AttackIntent.GetSingleDamage`: a move's damage as it would land on the player right now.
pub fn intent_damage(g: &Game, me: CreatureId, base: i32) -> i32 {
    if !hook::in_progress(g) {
        return base;
    }
    hook::modify_damage(g, Some(CreatureId::PLAYER), Some(me), Dec::from_i32(base), ValueProp::MOVE, None, DamageHooks::ALL, CardPreviewMode::None)
        .0
        .max(Dec::ZERO)
        .trunc_i32()
}

/// The intents of `me`'s next move.
pub fn monster_intents(g: &Game, me: CreatureId) -> Vec<IntentView> {
    monster::intents(g, me)
        .into_iter()
        .map(|intent| {
            let (damage, hits) = match intent {
                Intent::SingleAttack(a) | Intent::DeathBlow(a) => (Some(intent_damage(g, me, a.get(g, me))), Some(1)),
                Intent::MultiAttack(a, n) => (Some(intent_damage(g, me, a.get(g, me))), Some(n.get(g, me))),
                _ => (None, None),
            };
            let cards = match intent {
                Intent::Status(n) => Some(n.get(g, me)),
                _ => None,
            };
            IntentView { intent, damage, hits, cards }
        })
        .collect()
}

/// Total damage the enemies intend to deal this turn.
pub fn incoming_damage(g: &Game) -> i32 {
    let Some(c) = g.combat.as_deref() else { return 0 };
    c.enemies
        .iter()
        .filter(|e| g.is_alive(**e) && g.creature(**e).is_monster())
        .flat_map(|e| monster_intents(g, *e))
        .map(|i| i.damage.unwrap_or(0) * i.hits.unwrap_or(0).max(0))
        .sum()
}

/// The state id of `me`'s next move (`"STUNNED"` while stunned).
pub fn monster_move_id(g: &Game, me: CreatureId) -> Option<&'static str> {
    let m = g.creature(me).monster.as_ref()?;
    let s = m.next_move?;
    if s == STUNNED {
        return Some("STUNNED");
    }
    let graph = monster::graph_of(g, me);
    graph.states.get(s as usize).map(|st| st.id)
}

/// Every move state id of `me`'s move graph (for a bestiary-style listing).
pub fn monster_move_ids(g: &Game, me: CreatureId) -> Vec<&'static str> {
    if g.creature(me).monster.is_none() {
        return Vec::new();
    }
    monster::graph_of(g, me).states.iter().filter(|s| matches!(s.kind, StateKind::Move { .. })).map(|s| s.id).collect()
}

/// The draw pile as the game shows it: sorted by rarity then id, so the order is not revealed.
pub fn sorted_draw_pile(g: &Game) -> Vec<CardUid> {
    let Some(c) = g.combat.as_deref() else { return Vec::new() };
    let mut list = c.draw.clone();
    list.sort_by(|a, b| {
        let (ca, cb) = (g.card(*a), g.card(*b));
        (ca.rarity() as u8).cmp(&(cb.rarity() as u8)).then(ca.id.sort_rank().cmp(&cb.id.sort_rank()))
    });
    list
}

/// A power's displayed amount and (possibly computed) type.
pub fn power_display(g: &Game, p: PowerRef) -> (i32, PowerType) {
    let b = power_b(g.power(p).id);
    (b.display_amount(g, p), b.power_type(g, p))
}

/// The counter shown on a relic, if it has one.
pub fn relic_counter(g: &Game, r: RelicRef) -> Option<i32> {
    let inst = g.relic(r)?;
    relic_b(inst.id).display_amount(g, r)
}

/// Whether a relic is shown as used up.
pub fn relic_used_up(g: &Game, r: RelicRef) -> bool {
    g.relic(r).is_some_and(|inst| relic_b(inst.id).is_used_up(g, r))
}

// ------------------------------------------------------------------ model-specific description variables

/// A description variable that is not one of a model's numeric dynamic vars: the game's
/// `StringVar`s and `AddExtraArgsToDescription` arguments, as ids the caller can localize.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TextVar {
    Flag(bool),
    Card(CardId),
    /// Card instances, listed by title.
    Cards(Vec<CardUid>),
    Relic(RelicId),
    Enchantment(EnchantmentId),
    Affliction(AfflictionId),
    Character(CharacterId),
    Creature(CreatureId),
    /// A `StringVar` that has no value yet (templates then fall back to their generic wording).
    Empty,
}

fn id_slot<T: Copy>(all: &[T], v: i32) -> Option<T> {
    (v > 0).then(|| all.get((v - 1) as usize).copied()).flatten()
}

/// `CardModel.AddExtraArgsToDescription`. Only Mad Science has one: its rider flags, read from the
/// instance fields `TinkerTimeType` / `TinkerTimeRider` (`shared::mad_science`).
pub fn card_text_vars(g: &Game, card: CardUid) -> Vec<(&'static str, TextVar)> {
    let c = g.card(card);
    let mut out = Vec::new();
    if c.id == CardId::MadScience {
        // `TinkerTime.RiderEffect` in declaration order, `None` = 0.
        const RIDERS: [&str; 9] = ["Sapping", "Violence", "Choking", "Energized", "Wisdom", "Chaos", "Expertise", "Curious", "Improvement"];
        let rider = c.state[crate::shared::mad_science::TINKER_TIME_RIDER];
        out.push(("HasRider", TextVar::Flag(rider != 0)));
        for (i, name) in RIDERS.iter().enumerate() {
            out.push((*name, TextVar::Flag(rider == i as i32 + 1)));
        }
    }
    out
}

/// The `StringVar`s of relic `id`'s description. Per-instance values (the character Sea Glass
/// shows, the cards Pael's Tooth holds, ...) are read from the player's own relic when held.
/// Archaic Tooth's `StarterCard` / `AncientCard` depend on a content-side table and stay empty.
pub fn relic_text_vars(g: &Game, id: RelicId) -> Vec<(&'static str, TextVar)> {
    use crate::shared::relics;
    let state = g.get_relic(id).and_then(|r| g.relic(r)).map(|r| r.state);
    let slot = |i: usize| state.map_or(0, |s| s[i]);
    let or_empty = |v: Option<TextVar>| v.unwrap_or(TextVar::Empty);
    match id {
        RelicId::PaelsClaw => vec![("EnchantmentName", TextVar::Enchantment(EnchantmentId::Goopy))],
        RelicId::PaelsGrowth => vec![("EnchantmentName", TextVar::Enchantment(EnchantmentId::Clone))],
        RelicId::RoyalStamp => vec![("Enchantment", TextVar::Enchantment(EnchantmentId::RoyallyApproved))],
        RelicId::SeaGlass => vec![("Character", or_empty(id_slot(&CharacterId::ALL, slot(relics::sea_glass::CHARACTER_ID)).map(TextVar::Character)))],
        RelicId::DustyTome => vec![("AncientCard", or_empty(id_slot(&CardId::ALL, slot(relics::dusty_tome::ANCIENT_CARD)).map(TextVar::Card)))],
        RelicId::TouchOfOrobas => vec![
            ("StarterRelic", or_empty(id_slot(&RelicId::ALL, slot(relics::touch_of_orobas::STARTER_RELIC)).map(TextVar::Relic))),
            ("UpgradedRelic", or_empty(id_slot(&RelicId::ALL, slot(relics::touch_of_orobas::UPGRADED_RELIC)).map(TextVar::Relic))),
        ],
        RelicId::PaelsTooth => {
            let cards: Vec<CardUid> = state.map(|s| relics::paels_tooth::stored(&s).into_iter().filter(|c| c.idx() < g.cards.len()).collect()).unwrap_or_default();
            vec![("CardTitles", if cards.is_empty() { TextVar::Empty } else { TextVar::Cards(cards) })]
        }
        RelicId::ArchaicTooth => vec![("StarterCard", TextVar::Empty), ("AncientCard", TextVar::Empty)],
        _ => Vec::new(),
    }
}

/// The `StringVar`s of a power instance's description.
pub fn power_text_vars(g: &Game, p: PowerRef) -> Vec<(&'static str, TextVar)> {
    let inst = g.power(p);
    match inst.id {
        PowerId::GalvanicPower => vec![("AfflictionTitle", TextVar::Affliction(AfflictionId::Galvanized))],
        PowerId::VitalSparkPower => vec![("AfflictionTitle", TextVar::Affliction(AfflictionId::Tainted))],
        PowerId::NightmarePower => {
            vec![("Card", inst.card.filter(|c| c.idx() < g.cards.len()).map_or(TextVar::Empty, |c| TextVar::Cards(vec![c])))]
        }
        // Single player: the only creature a player can cover is their own pet.
        PowerId::InterceptPower => vec![("Covering", inst.target.or(inst.applier).map_or(TextVar::Empty, TextVar::Creature))],
        PowerId::GuardedPower | PowerId::FlankingPower | PowerId::KnockdownPower | PowerId::CoveredPower => {
            vec![("Applier", inst.applier.map_or(TextVar::Empty, TextVar::Creature))]
        }
        // `ApplierName` is only set when a monster applied the power.
        PowerId::ShrinkPower | PowerId::BarricadePower => {
            vec![("ApplierName", inst.applier.filter(|a| g.creatures.get(a.idx()).is_some_and(|c| c.monster.is_some())).map_or(TextVar::Empty, TextVar::Creature))]
        }
        _ => Vec::new(),
    }
}

// ------------------------------------------------------------------ run overview

/// The room a visited map point of the current act turned out to be (what an Unknown point revealed).
pub fn visited_room_type(g: &Game, coord: crate::map::MapCoord) -> Option<RoomType> {
    let run = g.run.as_deref()?;
    let hist = run.history.get(g.act_index as usize)?;
    let i = run.visited.iter().position(|c| *c == coord)?;
    // The act's history may start with rooms entered without travelling.
    let entry = hist.get(hist.len().checked_sub(run.visited.len())? + i)?;
    let m = run.map.as_ref()?;
    let p = m.get_point(coord.col, coord.row)?;
    (m.p(p).ty == entry.point_type).then(|| entry.rooms.first().copied()).flatten()
}

/// What the game-over screen sums up.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct RunSummary {
    pub floors: i32,
    /// 1-based act the run ended in.
    pub act: i32,
    pub bosses_slain: i32,
    pub elites_slain: i32,
    /// The bosses of the acts that were completed, in order.
    pub bosses: Vec<EncounterId>,
}

/// Counts from the run's map history. A fight the player died in does not count as won.
pub fn run_summary(g: &Game) -> RunSummary {
    let Some(run) = g.run.as_deref() else { return RunSummary { floors: g.total_floor, act: g.act_index + 1, ..Default::default() } };
    let victory = matches!(run.phase, crate::run::types::Phase::Finished { victory: true });
    let lost = matches!(run.phase, crate::run::types::Phase::Finished { victory: false }) || g.lost;
    let count = |ty: RoomType| -> i32 {
        let n = run.history.iter().flatten().filter(|e| e.rooms.contains(&ty)).count() as i32;
        // The room the run ended in was not cleared; one still being fought is not either.
        let open = run.history.last().and_then(|l| l.last()).is_some_and(|e| e.rooms.last() == Some(&ty)) && (lost || g.combat.as_deref().is_some_and(|c| c.in_progress));
        n - i32::from(open)
    };
    let done = if victory { run.acts.len() } else { (g.act_index.max(0) as usize).min(run.acts.len()) };
    let bosses = run.acts.iter().take(done).filter_map(|a| a.boss).collect();
    RunSummary { floors: g.total_floor, act: g.act_index + 1, bosses_slain: count(RoomType::Boss), elites_slain: count(RoomType::Elite), bosses }
}
