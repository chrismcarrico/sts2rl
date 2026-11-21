//! The game as the player sees it. Everything an agent is given goes through [`observe`]:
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
    /// In hand and playable right now.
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

#[derive(Serialize, Clone, Debug)]
pub struct OrbObs {
    pub id: OrbId,
    pub value: f64,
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
        keywords: c.keywords.bits(),
        enchantment: c.enchant.as_ref().map(|e| (e.id, e.amount)),
        affliction: c.afflict.as_ref().map(|a| (a.id, a.amount)),
        playable: in_combat_pile && c.pile == PileType::Hand && card::can_play(g, uid),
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
    let cr = g.creature(c);
    let alive = g.is_alive(c);
    let intents = if alive && cr.is_monster() && cr.side == CombatSide::Enemy {
        view::monster_intents(g, c).into_iter().map(|i| IntentObs { kind: intent_kind(&i.intent), damage: i.damage, hits: i.hits, cards: i.cards }).collect()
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
        ChoiceItem::Card(c) => OptionObs { card: Some(card_obs(g, *c)), ..blank_option(OptionKind::Card) },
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
                ShopEntryInfo::Card { card, on_sale, .. } => OptionObs { kind: OptionKind::ShopCard, card: Some(card_obs(g, *card)), on_sale: *on_sale, ..base },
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
            (None, Some(c)) => OptionObs { card: Some(card_obs(g, *c)), ..blank_option(OptionKind::Card) },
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

/// The visible state of `sim`.
pub fn observe(sim: &Sim) -> Observation {
    let g = &sim.g;
    let ctx = sim.context();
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
    let player = g.creature(CreatureId::PLAYER);
    let act = run_state.and_then(|r| r.acts.get(g.act_index as usize));
    let global = Global {
        character: g.players[0].character,
        ascension: g.ascension,
        act: g.act_index,
        floor: g.total_floor,
        gold: g.players[0].gold,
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
        energy: combat.map_or(0, |c| c.pcs[0].energy),
        max_energy: g.players[0].max_energy,
        stars: combat.map_or(0, |c| c.pcs[0].stars),
        turn: combat.map_or(0, |c| c.turn_number),
        round: combat.map_or(0, |c| c.round),
        orb_capacity: combat.map_or(0, |c| c.pcs[0].orb_capacity),
        draw_count: combat.map_or(0, |c| c.pcs[0].draw.len()),
        discard_count: combat.map_or(0, |c| c.pcs[0].discard.len()),
        exhaust_count: combat.map_or(0, |c| c.pcs[0].exhaust.len()),
        deck_count: g.players[0].deck.len(),
        potion_slots: g.players[0].potions.len(),
        incoming_damage: if combat.is_some() { view::incoming_damage(g) } else { 0 },
        boss: act.and_then(|a| a.boss),
        second_boss: act.and_then(|a| a.second_boss),
    };
    let (mut hand, mut cards) = (Vec::new(), Vec::new());
    let (mut powers, mut enemies, mut allies, mut orbs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    match combat {
        Some(c) => {
            hand.extend(c.pcs[0].hand.iter().map(|u| card_obs(g, *u)));
            // The game lists the draw pile by rarity and id (`view::sorted_draw_pile`); here ties
            // are broken by fields that say nothing about a card's position.
            let mut draw = c.pcs[0].draw.clone();
            draw.sort_by_key(|u| {
                let card = g.card(*u);
                (card.def().rarity as u8, card.id as u16, card.upgrade, u.0)
            });
            cards.extend(draw.into_iter().map(|u| card_obs(g, u)));
            cards.extend(c.pcs[0].discard.iter().chain(c.pcs[0].exhaust.iter()).map(|u| card_obs(g, *u)));
            powers = powers_obs(g, CreatureId::PLAYER);
            enemies.extend(c.enemies.iter().map(|e| creature_obs(g, *e)));
            allies.extend(c.allies.iter().filter(|a| **a != CreatureId::PLAYER).map(|a| creature_obs(g, *a)));
            orbs.extend(c.pcs[0].orbs.iter().map(|o| OrbObs { id: o.id, value: o.value.to_f64() }));
        }
        None => cards.extend(g.players[0].deck.iter().map(|u| card_obs(g, *u))),
    }
    let relics = g.players[0].relics.iter().map(|r| RelicObs { id: r.id, counter: view::relic_counter(g, r.uid), used_up: view::relic_used_up(g, r.uid) }).collect();
    let potions = g.players[0].potions.iter().map(|p| p.as_ref().map(|p| p.id)).collect();
    Observation { global, hand, cards, powers, enemies, allies, orbs, relics, potions, choice: choice_obs(sim), map: map_obs(g) }
}
