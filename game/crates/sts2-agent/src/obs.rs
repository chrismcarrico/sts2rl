//! The game as one player sees it. Everything an agent is given goes through [`observe_for`]
//! (or [`observe`], for the player the game is waiting on):
//! the draw pile is listed in the game's display order (not its real order), and nothing of the
//! RNG state, unopened card rewards, relic bags or upcoming encounters is included.

use serde::Serialize;

use sts2::core::card;
use sts2::core::exec::{Board, ChoiceItem};
use sts2::core::map::MapPointType;
use sts2::core::monster::Intent;
use sts2::core::run;
use sts2::core::run::rest::RestOption;
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::run::types::CardRewardAlt;
use sts2::core::view;
use sts2::*;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ContextKind {
    CombatPlay,
    Choice,
    CombatOver,
    GameOver,
    Map,
    RunOver,
}

#[derive(Serialize, Clone, Debug)]
pub struct Global {
    /// The observing player's slot and the number of players.
    pub player: u8,
    pub players: u8,
    /// The game is waiting on this player (`Sim::acting_players`).
    pub acting: bool,
    /// The player has ended their turn and waits for the others.
    pub ready: bool,
    /// The pending choice is this player's (`choice` is only shown then).
    pub my_choice: bool,
    pub character: CharacterId,
    pub ascension: u8,
    /// 0-based.
    pub act: i32,
    pub floor: i32,
    pub gold: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub context: ContextKind,
    pub select_kind: Option<SelectKind>,
    /// Set once the run or the sandbox combat is over.
    pub victory: Option<bool>,
    pub in_combat: bool,
    pub room_type: Option<RoomType>,
    pub encounter: Option<EncounterId>,
    pub event: Option<EventId>,
    pub event_page: u16,
    pub energy: i32,
    pub max_energy: i32,
    pub stars: i32,
    pub turn: i32,
    pub round: i32,
    pub orb_capacity: i32,
    pub draw_count: usize,
    pub discard_count: usize,
    pub exhaust_count: usize,
    pub deck_count: usize,
    pub potion_slots: usize,
    /// Total damage the enemies' shown intents add up to.
    pub incoming_damage: i32,
    /// The act's boss, as the map shows it.
    pub boss: Option<EncounterId>,
    pub second_boss: Option<EncounterId>,
}

#[derive(Serialize, Clone, Debug)]
pub struct CardObs {
    pub uid: u32,
    pub id: CardId,
    pub upgrade: u8,
    pub pile: PileType,
    /// Current energy cost (-1: none). For an X card, see `costs_x`.
    pub cost: i32,
    pub costs_x: bool,
    /// Current star cost (-1: none).
    pub star_cost: i32,
    /// Bits of `Keywords`: Exhaust 1, Ethereal 2, Innate 4, Unplayable 8, Retain 16, Sly 32, Eternal 64.
    pub keywords: u8,
    pub enchantment: Option<(EnchantmentId, i32)>,
    pub affliction: Option<(AfflictionId, i32)>,
    /// In hand and playable right now by the observing player (a card that needs a target has one;
    /// false while a choice is pending or after the player's turn has ended).
    pub playable: bool,
    /// The damage / block number on the card face, where it has one.
    pub damage: Option<i32>,
    pub block: Option<i32>,
}

#[derive(Serialize, Clone, Debug)]
pub struct PowerObs {
    pub id: PowerId,
    pub amount: i32,
    pub debuff: bool,
}

/// `monster::Intent` without its amounts.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum IntentKind {
    SingleAttack,
    MultiAttack,
    DeathBlow,
    Buff,
    Debuff,
    Defend,
    Status,
    Summon,
    Stun,
    Sleep,
    Hidden,
    Heal,
    CardDebuff,
    Escape,
    Unknown,
}
pub const INTENT_KINDS: usize = 15;

#[derive(Serialize, Clone, Debug)]
pub struct IntentObs {
    pub kind: IntentKind,
    pub damage: Option<i32>,
    pub hits: Option<i32>,
    pub cards: Option<i32>,
}

#[derive(Serialize, Clone, Debug)]
pub struct CreatureObs {
    pub creature: u16,
    pub monster: Option<MonsterId>,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub alive: bool,
    pub hittable: bool,
    pub intents: Vec<IntentObs>,
    pub powers: Vec<PowerObs>,
}

/// Another player, as the observing player sees them.
#[derive(Serialize, Clone, Debug)]
pub struct TeammateObs {
    pub player: u8,
    /// Their creature: the target of an action that names this teammate.
    pub creature: u16,
    pub character: CharacterId,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub alive: bool,
    pub gold: i32,
    pub deck_count: usize,
    pub energy: i32,
    pub stars: i32,
    pub hand_count: usize,
    pub ready: bool,
    pub acting: bool,
    /// Their vote for the next map point (column, row), once cast.
    pub vote: Option<(i32, i32)>,
    pub powers: Vec<PowerObs>,
}

#[derive(Serialize, Clone, Debug)]
pub struct OrbObs {
    pub id: OrbId,
    /// The orb's own state (Dark's stored evoke value, Glass's current passive).
    pub value: f64,
    /// What its passive and its evoke would do now (Focus and other modifiers applied).
    pub passive: f64,
    pub evoke: f64,
}

#[derive(Serialize, Clone, Debug)]
pub struct RelicObs {
    pub id: RelicId,
    pub counter: Option<i32>,
    pub used_up: bool,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionKind {
    Card,
    /// An unopened card reward.
    CardPack,
    Relic,
    Potion,
    Gold,
    RemoveCard,
    Linked,
    CardRewardSkip,
    CardRewardReroll,
    CardRewardCustom,
    ShopCard,
    ShopRelic,
    ShopPotion,
    ShopRemoval,
    Rest,
    Event,
    Text,
    Cell,
    /// An option that is only an index (a generic option list).
    Index,
}
pub const OPTION_KINDS: usize = 19;
pub const REST_OPTIONS: usize = 8;

/// One option of the pending choice, flattened: the fields that do not apply are empty.
#[derive(Serialize, Clone, Debug)]
pub struct OptionObs {
    pub kind: OptionKind,
    pub card: Option<CardObs>,
    pub relic: Option<RelicId>,
    pub potion: Option<PotionId>,
    /// Gold, cards in a pack, the Smith count.
    pub amount: i32,
    pub cost: i32,
    pub affordable: bool,
    pub on_sale: bool,
    pub locked: bool,
    pub picked: bool,
    pub rest: Option<RestOption>,
    /// Event option key, or the text of a text option.
    pub key: Option<String>,
    pub cell: Option<(u8, u8)>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ChoiceObs {
    pub kind: SelectKind,
    pub min: u16,
    pub max: u16,
    pub can_skip: bool,
    pub picked: Vec<u16>,
    pub pile: PileType,
    pub page: Option<String>,
    pub options: Vec<OptionObs>,
    pub board: Option<Board>,
}

#[derive(Serialize, Clone, Debug)]
pub struct MapPointObs {
    pub col: i32,
    pub row: i32,
    pub ty: MapPointType,
    pub visited: bool,
    pub current: bool,
    pub reachable: bool,
    pub children: Vec<(i32, i32)>,
}

#[derive(Serialize, Clone, Debug)]
pub struct MapObs {
    pub cols: usize,
    pub rows: usize,
    pub points: Vec<MapPointObs>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Observation {
    pub global: Global,
    /// In hand order: `PlayCard { hand }` indexes this list.
    pub hand: Vec<CardObs>,
    /// In combat: draw pile (display order), discard pile, exhaust pile. Otherwise the deck.
    pub cards: Vec<CardObs>,
    pub powers: Vec<PowerObs>,
    /// In the combat's enemy order: a target is named by its position here.
    pub enemies: Vec<CreatureObs>,
    /// The player's pets.
    pub allies: Vec<CreatureObs>,
    /// The other players, in this player's relative order (`actions::teammates`).
    pub teammates: Vec<TeammateObs>,
    pub orbs: Vec<OrbObs>,
    pub relics: Vec<RelicObs>,
    /// By belt slot.
    pub potions: Vec<Option<PotionId>>,
    pub choice: Option<ChoiceObs>,
    pub map: Option<MapObs>,
}

fn intent_kind(i: &Intent) -> IntentKind {
    match i {
        Intent::SingleAttack(_) => IntentKind::SingleAttack,
        Intent::MultiAttack(..) => IntentKind::MultiAttack,
        Intent::DeathBlow(_) => IntentKind::DeathBlow,
        Intent::Buff => IntentKind::Buff,
        Intent::Debuff => IntentKind::Debuff,
        Intent::Defend => IntentKind::Defend,
        Intent::Status(_) => IntentKind::Status,
        Intent::Summon => IntentKind::Summon,
        Intent::Stun => IntentKind::Stun,
        Intent::Sleep => IntentKind::Sleep,
        Intent::Hidden => IntentKind::Hidden,
        Intent::Heal => IntentKind::Heal,
        Intent::CardDebuff => IntentKind::CardDebuff,
        Intent::Escape => IntentKind::Escape,
        Intent::Unknown => IntentKind::Unknown,
    }
}

/// A card that needs a target has one it may be played at (as `Sim::legal_actions` requires).
fn has_target(g: &Game, uid: CardUid) -> bool {
    let Some(c) = g.combat.as_deref() else { return false };
    match card::target_type(g, uid) {
        TargetType::AnyEnemy => c.enemies.iter().any(|&e| card::is_valid_target(g, uid, Some(e)) && g.is_hittable(e)),
        TargetType::AnyAlly => card::living_teammates(g, g.card(uid).owner).into_iter().any(|t| card::is_valid_target(g, uid, Some(t))),
        _ => true,
    }
}

/// A card shown as an option of a choice: it is not playable while the choice is pending.
fn option_card(g: &Game, uid: CardUid) -> CardObs {
    CardObs { playable: false, ..card_obs(g, uid) }
}

pub fn card_obs(g: &Game, uid: CardUid) -> CardObs {
    let c = g.card(uid);
    let in_combat_pile = g.in_combat() && c.pile.is_combat_pile();
    let (mut damage, mut block) = (None, None);
    if in_combat_pile {
        for v in view::card_vars(g, uid, None) {
            match v.kind {
                VarKind::Damage | VarKind::CalculatedDamage | VarKind::OstyDamage if damage.is_none() => damage = Some(v.value.trunc_i32()),
                VarKind::Block | VarKind::CalculatedBlock if block.is_none() => block = Some(v.value.trunc_i32()),
                _ => {}
            }
        }
    } else {
        for (i, v) in c.def().vars.iter().enumerate() {
            let own = c.vars.get(i).copied().unwrap_or(v.base).trunc_i32();
            match v.kind {
                VarKind::Damage | VarKind::OstyDamage if damage.is_none() => damage = Some(own),
                VarKind::Block if block.is_none() => block = Some(own),
                _ => {}
            }
        }
    }
    CardObs {
        uid: uid.0,
        id: c.id,
        upgrade: c.upgrade,
        pile: c.pile,
        cost: card::cost(g, uid),
        costs_x: c.cost.costs_x,
        star_cost: card::star_cost_with_modifiers(g, uid),
        // In-combat keywords (Hex's Ethereal), plus those given for this turn only (Hand Trick's Sly,
        // Well-Laid Plans' Retain).
        keywords: (card::keywords(g, uid)
            | if c.single_turn_sly { Keywords::SLY } else { Keywords::empty() }
            | if c.single_turn_retain { Keywords::RETAIN } else { Keywords::empty() })
        .bits(),
        enchantment: c.enchant.as_ref().map(|e| (e.id, e.amount)),
        affliction: c.afflict.as_ref().map(|a| (a.id, a.amount)),
        playable: in_combat_pile && c.pile == PileType::Hand && card::can_play(g, uid) && has_target(g, uid),
        damage,
        block,
    }
}

fn powers_obs(g: &Game, c: CreatureId) -> Vec<PowerObs> {
    g.powers_of(c)
        .map(|p| {
            let (amount, ty) = view::power_display(g, p);
            PowerObs { id: g.power(p).id, amount, debuff: ty == PowerType::Debuff }
        })
        .collect()
}

fn creature_obs(g: &Game, c: CreatureId) -> CreatureObs {
    creature_obs_for(g, c, PlayerId::P0)
}

/// `c` as player `who` sees it: intent damage as it would land on `who`.
fn creature_obs_for(g: &Game, c: CreatureId, who: PlayerId) -> CreatureObs {
    let cr = g.creature(c);
    let alive = g.is_alive(c);
    let intents = if alive && cr.is_monster() && cr.side == CombatSide::Enemy {
        view::monster_intents_on(g, c, who.creature()).into_iter().map(|i| IntentObs { kind: intent_kind(&i.intent), damage: i.damage, hits: i.hits, cards: i.cards }).collect()
    } else {
        Vec::new()
    };
    CreatureObs {
        creature: c.0,
        monster: cr.monster.as_ref().map(|m| m.id),
        hp: cr.hp,
        max_hp: cr.max_hp,
        block: cr.block,
        alive,
        hittable: g.is_hittable(c),
        intents,
        powers: powers_obs(g, c),
    }
}

fn blank_option(kind: OptionKind) -> OptionObs {
    OptionObs { kind, card: None, relic: None, potion: None, amount: 0, cost: 0, affordable: true, on_sale: false, locked: false, picked: false, rest: None, key: None, cell: None }
}

fn option_obs(g: &Game, item: &ChoiceItem) -> OptionObs {
    match item {
        ChoiceItem::Card(c) => OptionObs { card: Some(option_card(g, *c)), ..blank_option(OptionKind::Card) },
        // The cards of a reward are shown once it is opened.
        ChoiceItem::CardPack(cards) => OptionObs { amount: cards.len() as i32, ..blank_option(OptionKind::CardPack) },
        ChoiceItem::Relic(r) => OptionObs { relic: Some(*r), ..blank_option(OptionKind::Relic) },
        ChoiceItem::Potion(p) => OptionObs { potion: Some(*p), ..blank_option(OptionKind::Potion) },
        ChoiceItem::Gold(n) => OptionObs { amount: *n, ..blank_option(OptionKind::Gold) },
        ChoiceItem::RemoveCard => blank_option(OptionKind::RemoveCard),
        ChoiceItem::Linked => blank_option(OptionKind::Linked),
        ChoiceItem::CardRewardAlt(alt) => match alt {
            CardRewardAlt::Skip => blank_option(OptionKind::CardRewardSkip),
            CardRewardAlt::Reroll => blank_option(OptionKind::CardRewardReroll),
            CardRewardAlt::Custom { owner, .. } => OptionObs { relic: Some(*owner), ..blank_option(OptionKind::CardRewardCustom) },
        },
        ChoiceItem::ShopEntry { entry, cost, affordable } => {
            let base = OptionObs { cost: *cost, affordable: *affordable, ..blank_option(OptionKind::ShopRemoval) };
            match entry {
                ShopEntryInfo::Card { card, on_sale, .. } => OptionObs { kind: OptionKind::ShopCard, card: Some(option_card(g, *card)), on_sale: *on_sale, ..base },
                ShopEntryInfo::Relic(r) => OptionObs { kind: OptionKind::ShopRelic, relic: Some(*r), ..base },
                ShopEntryInfo::Potion(p) => OptionObs { kind: OptionKind::ShopPotion, potion: Some(*p), ..base },
                ShopEntryInfo::CardRemoval => base,
            }
        }
        ChoiceItem::RestOption(r) => {
            let amount = if let RestOption::Smith { count } = r { *count } else { 0 };
            OptionObs { rest: Some(*r), amount, ..blank_option(OptionKind::Rest) }
        }
        ChoiceItem::EventOption { key, locked, relic, .. } => OptionObs { key: Some(key.clone()), locked: *locked, relic: *relic, ..blank_option(OptionKind::Event) },
        ChoiceItem::Text(t) => OptionObs { key: Some(t.clone()), ..blank_option(OptionKind::Text) },
        ChoiceItem::Cell { x, y } => OptionObs { cell: Some((*x, *y)), ..blank_option(OptionKind::Cell) },
    }
}

fn choice_obs(sim: &Sim) -> Option<ChoiceObs> {
    let (req, picked) = sim.pending_choice()?;
    let g = &sim.g;
    let n = req.option_count as usize;
    let mut options: Vec<OptionObs> = (0..n)
        .map(|i| match (req.items.get(i), req.cards.get(i)) {
            (Some(item), _) => option_obs(g, item),
            (None, Some(c)) => OptionObs { card: Some(option_card(g, *c)), ..blank_option(OptionKind::Card) },
            (None, None) => blank_option(OptionKind::Index),
        })
        .collect();
    for &p in picked {
        if let Some(o) = options.get_mut(p as usize) {
            o.picked = true;
        }
    }
    Some(ChoiceObs { kind: req.kind, min: req.min, max: req.max, can_skip: req.can_skip, picked: picked.to_vec(), pile: req.pile, page: req.page.clone(), options, board: req.board.as_deref().cloned() })
}

fn map_obs(g: &Game) -> Option<MapObs> {
    let r = g.run.as_deref()?;
    let m = r.map.as_ref()?;
    let current = run::current_map_point(g);
    let reachable = if matches!(r.phase, run::types::Phase::Map) { run::travelable_coords(g) } else { Vec::new() };
    // Points that generation pruned stay in the list but are not on the grid.
    let on_grid = |i: usize, p: &sts2::core::map::MapPoint| p.coord.col >= 0 && p.coord.row >= 0 && (p.coord.col as usize) < m.cols && (p.coord.row as usize) < m.rows && m.at(p.coord.col as usize, p.coord.row as usize) == Some(i as u16);
    let points = m
        .points
        .iter()
        .enumerate()
        .filter(|(i, p)| on_grid(*i, p))
        .map(|(i, p)| MapPointObs {
            col: p.coord.col,
            row: p.coord.row,
            ty: p.ty,
            visited: r.visited.contains(&p.coord),
            current: current == Some(i as u16),
            reachable: reachable.contains(&p.coord),
            children: p.children.iter().map(|q| (m.p(*q).coord.col, m.p(*q).coord.row)).collect(),
        })
        .collect();
    Some(MapObs { cols: m.cols, rows: m.rows, points })
}

/// The visible state of `sim` for the player it is waiting on (the only one in single player).
pub fn observe(sim: &Sim) -> Observation {
    observe_for(sim, sim.default_actor())
}

/// The observing player's `PlayerCombatState`.
fn pc_of(c: &Combat, who: PlayerId) -> &PlayerCombat {
    &c.pcs[who.idx()]
}

/// The visible state of `sim` for player `who`.
pub fn observe_for(sim: &Sim, who: PlayerId) -> Observation {
    let g = &sim.g;
    let ctx = sim.context();
    let acting = sim.acting_players();
    let (context, select_kind, victory) = match ctx {
        Context::CombatPlay => (ContextKind::CombatPlay, None, None),
        Context::Choice(k) => (ContextKind::Choice, Some(k), None),
        Context::CombatOver { victory } => (ContextKind::CombatOver, None, Some(victory)),
        Context::GameOver => (ContextKind::GameOver, None, Some(false)),
        Context::Map => (ContextKind::Map, None, None),
        Context::RunOver { victory } => (ContextKind::RunOver, None, Some(victory)),
    };
    let combat = g.combat.as_deref().filter(|c| !c.ended);
    let run_state = g.run.as_deref();
    let player = g.creature(who.creature());
    let me = g.player(who);
    let act = run_state.and_then(|r| r.acts.get(g.act_index as usize));
    let my_choice = sim.pending_choice().is_some_and(|(r, _)| r.player == who);
    // A teammate's pending choice: only that someone is choosing, not what.
    let select_kind = if my_choice { select_kind } else { None };
    let global = Global {
        player: who.0,
        players: g.players.len() as u8,
        acting: acting.contains(&who),
        ready: combat.is_some_and(|c| pc_of(c, who).ready_to_end_turn),
        my_choice,
        character: me.character,
        ascension: g.ascension,
        act: g.act_index,
        floor: g.total_floor,
        gold: me.gold,
        hp: player.hp,
        max_hp: player.max_hp,
        block: player.block,
        context,
        select_kind,
        victory,
        in_combat: combat.is_some(),
        room_type: run_state.map(|r| r.room_type).or(combat.map(|c| c.room_type)),
        encounter: combat.and_then(|c| c.encounter),
        event: run_state.and_then(|r| r.event.as_ref()).map(|e| e.id),
        event_page: run_state.and_then(|r| r.event.as_ref()).map_or(0, |e| e.page),
        energy: combat.map_or(0, |c| pc_of(c, who).energy),
        // `PlayerCombatState.MaxEnergy` in combat (with `ModifyMaxEnergy`), the base value otherwise.
        max_energy: if combat.is_some() { sts2::core::combat::max_energy(g, who) } else { me.max_energy },
        stars: combat.map_or(0, |c| pc_of(c, who).stars),
        turn: combat.map_or(0, |c| c.turn_number),
        round: combat.map_or(0, |c| c.round),
        orb_capacity: combat.map_or(0, |c| pc_of(c, who).orb_capacity),
        draw_count: combat.map_or(0, |c| pc_of(c, who).draw.len()),
        discard_count: combat.map_or(0, |c| pc_of(c, who).discard.len()),
        exhaust_count: combat.map_or(0, |c| pc_of(c, who).exhaust.len()),
        deck_count: me.deck.len(),
        potion_slots: me.potions.len(),
        incoming_damage: if combat.is_some() { view::incoming_damage_on(g, who.creature()) } else { 0 },
        boss: act.and_then(|a| a.boss),
        second_boss: act.and_then(|a| a.second_boss),
    };
    let (mut hand, mut cards) = (Vec::new(), Vec::new());
    let (mut powers, mut enemies, mut allies, mut orbs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    match combat {
        Some(c) => {
            hand.extend(pc_of(c, who).hand.iter().map(|u| card_obs(g, *u)));
            // A card is playable only when `who` may play cards now: their turn is open (not ended,
            // alive) and no choice is pending, as `legal_actions_for(who)` requires.
            if !(ctx == Context::CombatPlay && acting.contains(&who)) {
                hand.iter_mut().for_each(|h| h.playable = false);
            }
            // The game lists the draw pile by rarity and id (`view::sorted_draw_pile`); here ties
            // are broken by fields that say nothing about a card's position.
            let mut draw = pc_of(c, who).draw.clone();
            draw.sort_by_key(|u| {
                let card = g.card(*u);
                (card.def().rarity as u8, card.id as u16, card.upgrade, u.0)
            });
            cards.extend(draw.into_iter().map(|u| card_obs(g, u)));
            cards.extend(pc_of(c, who).discard.iter().chain(pc_of(c, who).exhaust.iter()).map(|u| card_obs(g, *u)));
            powers = powers_obs(g, who.creature());
            enemies.extend(c.enemies.iter().map(|e| creature_obs_for(g, *e, who)));
            // This player's pets (the other players are `teammates`).
            allies.extend(c.allies.iter().filter(|a| g.creature(**a).pet_owner == Some(who)).map(|a| creature_obs(g, *a)));
            orbs.extend(pc_of(c, who).orbs.iter().map(|o| OrbObs {
                id: o.id,
                value: o.value.to_f64(),
                passive: sts2::core::orbs::passive_val(g, o).to_f64(),
                evoke: sts2::core::orbs::evoke_val(g, o).to_f64(),
            }));
        }
        None => cards.extend(me.deck.iter().map(|u| card_obs(g, *u))),
    }
    let teammates = crate::actions::teammates(g, who)
        .into_iter()
        .map(|q| {
            let cr = g.creature(q.creature());
            let qc = combat.map(|c| &c.pcs[q.idx()]);
            TeammateObs {
                player: q.0,
                creature: q.creature().0,
                character: g.player(q).character,
                hp: cr.hp,
                max_hp: cr.max_hp,
                block: cr.block,
                alive: cr.is_alive(),
                gold: g.player(q).gold,
                deck_count: g.player(q).deck.len(),
                energy: qc.map_or(0, |p| p.energy),
                stars: qc.map_or(0, |p| p.stars),
                hand_count: qc.map_or(0, |p| p.hand.len()),
                ready: qc.is_some_and(|p| p.ready_to_end_turn),
                acting: acting.contains(&q),
                vote: run_state.and_then(|r| r.map_votes.get(q.idx()).copied().flatten()).map(|c| (c.col, c.row)),
                powers: if combat.is_some() { powers_obs(g, q.creature()) } else { Vec::new() },
            }
        })
        .collect();
    let relics = me.relics.iter().map(|r| RelicObs { id: r.id, counter: view::relic_counter(g, r.uid), used_up: view::relic_used_up(g, r.uid) }).collect();
    let potions = me.potions.iter().map(|p| p.as_ref().map(|p| p.id)).collect();
    let choice = if my_choice { choice_obs(sim) } else { None };
    Observation { global, hand, cards, powers, enemies, allies, teammates, orbs, relics, potions, choice, map: map_obs(g) }
}
