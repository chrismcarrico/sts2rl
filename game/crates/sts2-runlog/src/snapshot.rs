//! Reading the game into records: player resources, the board during a fight, the options of a
//! choice, and differences between two player states.

use std::collections::BTreeMap;

use sts2::core::exec::ChoiceItem;
use sts2::core::monster::Intent;
use sts2::core::run::rest::RestOption;
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::run::types::CardRewardAlt;
use sts2::core::view;
use sts2::*;
use sts2_tui::{fmt, text};

use crate::names::id;
use crate::schema::*;

// ------------------------------------------------------------------ players

pub fn player_states(g: &Game, gl: &mut Glossary) -> Vec<PlayerState> {
    g.players
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let cr = &g.creatures[k];
            PlayerState {
                seat: k as u8,
                hp: cr.hp,
                max_hp: cr.max_hp,
                gold: p.gold,
                deck: p.deck.iter().map(|&c| gl.card(g, c)).collect(),
                relics: p.relics.iter().map(|r| gl.relic(g, r.id)).collect(),
                potions: p.potions.iter().map(|x| x.as_ref().map(|x| gl.potion(g, x.id))).collect(),
            }
        })
        .collect()
}

/// Multiset difference: (in `b` but not `a`, in `a` but not `b`).
fn diff<'a>(a: impl IntoIterator<Item = &'a String>, b: impl IntoIterator<Item = &'a String>) -> (Vec<String>, Vec<String>) {
    let mut count: BTreeMap<&str, i32> = BTreeMap::new();
    for x in a {
        *count.entry(x).or_default() -= 1;
    }
    for x in b {
        *count.entry(x).or_default() += 1;
    }
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for (k, n) in count {
        added.extend((0..n.max(0)).map(|_| k.to_string()));
        removed.extend((0..(-n).max(0)).map(|_| k.to_string()));
    }
    (added, removed)
}

fn base_key(s: &str) -> &str {
    s.split_once('+').map_or(s, |(b, _)| b)
}

pub fn changes(a: &PlayerState, b: &PlayerState) -> Changes {
    let (mut cards_added, mut cards_removed) = diff(&a.deck, &b.deck);
    // `X` removed and `X+` added is an upgrade.
    let mut cards_upgraded = Vec::new();
    let mut i = 0;
    while i < cards_added.len() {
        let add = &cards_added[i];
        match cards_removed.iter().position(|r| base_key(r) == base_key(add) && r.len() < add.len()) {
            Some(j) => {
                cards_removed.remove(j);
                cards_upgraded.push(cards_added.remove(i));
            }
            None => i += 1,
        }
    }
    let (relics_added, relics_removed) = diff(&a.relics, &b.relics);
    let (potions_added, potions_removed) = diff(a.potions.iter().flatten(), b.potions.iter().flatten());
    Changes { seat: b.seat, hp: b.hp - a.hp, max_hp: b.max_hp - a.max_hp, gold: b.gold - a.gold, cards_added, cards_removed, cards_upgraded, relics_added, relics_removed, potions_added, potions_removed }
}

/// The non-empty changes between two snapshots of every player.
pub fn all_changes(a: &[PlayerState], b: &[PlayerState]) -> Vec<Changes> {
    a.iter().zip(b).map(|(a, b)| changes(a, b)).filter(|c| !c.is_empty()).collect()
}

// ------------------------------------------------------------------ the board

fn powers(g: &Game, gl: &mut Glossary, c: CreatureId) -> Vec<PowerState> {
    g.powers_of(c)
        .map(|p| {
            let (amount, _) = view::power_display(g, p);
            PowerState { id: gl.power(g, p), amount }
        })
        .collect()
}

fn intent_kind(i: &Intent) -> &'static str {
    match i {
        Intent::SingleAttack(_) | Intent::MultiAttack(..) => "attack",
        Intent::DeathBlow(_) => "death_blow",
        Intent::Buff => "buff",
        Intent::Debuff => "debuff",
        Intent::Defend => "defend",
        Intent::Status(_) => "status",
        Intent::Summon => "summon",
        Intent::Stun => "stun",
        Intent::Sleep => "sleep",
        Intent::Heal => "heal",
        Intent::CardDebuff => "card_debuff",
        Intent::Escape => "escape",
        Intent::Hidden | Intent::Unknown => "unknown",
    }
}

fn creature(g: &Game, gl: &mut Glossary, c: CreatureId) -> CreatureState {
    let cr = g.creature(c);
    let monster = cr.monster.as_ref().map(|m| m.id);
    let enemy = monster.is_some() && cr.side == CombatSide::Enemy;
    let (intents, next_move) = if enemy {
        let intents = view::monster_intents(g, c).iter().map(|v| IntentState { kind: intent_kind(&v.intent).into(), damage: v.damage, hits: v.hits, cards: v.cards }).collect();
        let next = view::monster_move_id(g, c).zip(monster).map(|(mv, m)| text::move_name(m, mv));
        (intents, next)
    } else {
        (Vec::new(), None)
    };
    CreatureState { cid: c.0, monster: monster.map(|m| gl.monster(m)), hp: cr.hp, max_hp: cr.max_hp, block: cr.block, powers: powers(g, gl, c), intents, next_move }
}

fn counts(g: &Game, gl: &mut Glossary, cards: &[CardUid]) -> BTreeMap<String, u32> {
    let mut m = BTreeMap::new();
    for &c in cards {
        *m.entry(gl.card(g, c)).or_default() += 1;
    }
    m
}

/// The board. `legal[k]`: player `k`'s legal actions (for which hand cards are playable);
/// `piles[k]`: whether to include player `k`'s pile contents.
pub fn combat_state(g: &Game, gl: &mut Glossary, legal: &[Vec<Action>], piles: &[bool]) -> CombatState {
    let c = g.combat();
    let mut players = Vec::new();
    let mut pets = Vec::new();
    for (k, p) in g.players.iter().enumerate() {
        let cr = &g.creatures[k];
        let pc = &c.pcs[k];
        let me = PlayerId(k as u8).creature();
        let playable = |i: usize| legal.get(k).is_some_and(|l| l.iter().any(|a| matches!(*a, Action::PlayCard { hand, .. } if hand as usize == i)));
        let hand = pc
            .hand
            .iter()
            .enumerate()
            .map(|(i, &uid)| HandCard { card: gl.card(g, uid), uid: uid.0, cost: text::card_cost(g, uid), playable: playable(i), mods: text::card_mods(g, uid) })
            .collect();
        let contents = piles.get(k).copied().unwrap_or(false).then(|| Piles { draw: counts(g, gl, &pc.draw), discard: counts(g, gl, &pc.discard), exhaust: counts(g, gl, &pc.exhaust) });
        let orbs = pc
            .orbs
            .iter()
            .map(|o| OrbState { id: gl.orb(g, o), passive: text::dec(sts2::core::orbs::passive_val(g, o)), evoke: text::dec(sts2::core::orbs::evoke_val(g, o)) })
            .collect();
        players.push(CombatPlayerState {
            seat: k as u8,
            hp: cr.hp,
            max_hp: cr.max_hp,
            block: cr.block,
            energy: pc.energy,
            max_energy: p.max_energy,
            stars: pc.stars,
            powers: powers(g, gl, me),
            orbs,
            orb_slots: pc.orb_capacity,
            hand,
            draw: pc.draw.len() as u32,
            discard: pc.discard.len() as u32,
            exhaust: pc.exhaust.len() as u32,
            piles: contents,
            potions: p.potions.iter().map(|x| x.as_ref().map(|x| gl.potion(g, x.id))).collect(),
            ended_turn: pc.ready_to_end_turn,
        });
        for &pet in &pc.pets {
            if g.is_alive(pet) {
                pets.push(creature(g, gl, pet));
            }
        }
    }
    let enemies = c.enemies.iter().filter(|&&e| g.is_alive(e)).map(|&e| creature(g, gl, e)).collect();
    CombatState { players, pets, enemies }
}

// ------------------------------------------------------------------ choices

fn plain(segs: &[fmt::Seg]) -> Option<String> {
    let s = fmt::plain_text(segs);
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

pub fn title(g: &Game, req: &ChoiceRequest) -> String {
    text::choice_title(g, req)
}

/// The instruction line of a card selection.
pub fn prompt(g: &Game, req: &ChoiceRequest) -> Option<String> {
    if req.cards.is_empty() {
        return None;
    }
    plain(&text::choice_prompt(g, req))
}

/// What asked: the relic or card, else the event, else the room type.
pub fn source(g: &Game, req: &ChoiceRequest) -> Option<String> {
    let model = match req.source {
        Some(ModelRef::Relic(r)) => g.relic(r).map(|x| id(x.id)),
        Some(ModelRef::Card(c)) if c.idx() < g.cards.len() => Some(id(g.card(c).id)),
        _ => None,
    };
    model.or_else(|| {
        let run = g.run.as_deref()?;
        Some(match &run.event {
            Some(e) => id(e.id),
            None => id(run.room_type),
        })
    })
}

fn rest_id(o: &RestOption) -> String {
    match o {
        RestOption::Smith { .. } => "Smith".into(),
        o => id(o),
    }
}

fn item(g: &Game, gl: &mut Glossary, it: &ChoiceItem) -> OptionInfo {
    let label = text::item_label(g, it);
    let o = |kind: &str| OptionInfo { label: label.clone(), kind: kind.into(), ..Default::default() };
    match it {
        ChoiceItem::Card(c) => OptionInfo { id: Some(gl.card(g, *c)), ..o("card") },
        ChoiceItem::CardPack(cs) => OptionInfo { cards: Some(cs.iter().map(|&c| gl.card(g, c)).collect()), ..o("card_reward") },
        ChoiceItem::Relic(r) => OptionInfo { id: Some(gl.relic(g, *r)), ..o("relic") },
        ChoiceItem::Potion(p) => OptionInfo { id: Some(gl.potion(g, *p)), ..o("potion") },
        ChoiceItem::Gold(n) => OptionInfo { amount: Some(*n), ..o("gold") },
        ChoiceItem::RemoveCard => o("remove_card"),
        ChoiceItem::Linked => o("linked"),
        ChoiceItem::CardRewardAlt(a) => match a {
            CardRewardAlt::Skip => o("skip"),
            CardRewardAlt::Reroll => o("reroll"),
            CardRewardAlt::Custom { owner, .. } => OptionInfo { id: Some(gl.relic(g, *owner)), ..o("alt") },
        },
        ChoiceItem::ShopEntry { entry, cost, affordable } => {
            let base = |kind: &str, id: Option<String>| OptionInfo { id, cost: Some(*cost), disabled: !affordable, ..o(kind) };
            match entry {
                ShopEntryInfo::Card { card, .. } => base("shop_card", Some(gl.card(g, *card))),
                ShopEntryInfo::Relic(r) => base("shop_relic", Some(gl.relic(g, *r))),
                ShopEntryInfo::Potion(p) => base("shop_potion", Some(gl.potion(g, *p))),
                ShopEntryInfo::CardRemoval => base("shop_removal", None),
            }
        }
        ChoiceItem::RestOption(r) => OptionInfo { id: Some(rest_id(r)), text: plain(&text::rest_option(g, *r).1), ..o("rest") },
        ChoiceItem::EventOption { key, locked, relic, text: t } => {
            let (title, desc) = text::event_option(g, key, *relic, t);
            OptionInfo { label: title, kind: "event_option".into(), id: Some(key.clone()), relic: relic.map(|r| gl.relic(g, r)), text: plain(&desc), disabled: *locked, ..Default::default() }
        }
        ChoiceItem::Text(s) => OptionInfo { id: Some(s.clone()), ..o("text") },
        ChoiceItem::Cell { x, y } => OptionInfo { at: Some([*x as i32, *y as i32]), ..o("cell") },
    }
}

/// One entry per option of `req`, in option-index order.
pub fn options(g: &Game, gl: &mut Glossary, req: &ChoiceRequest) -> Vec<OptionInfo> {
    let mut out = Vec::new();
    if !req.groups.is_empty() {
        let mut i = 0usize;
        for &n in &req.groups {
            let end = (i + n as usize).min(req.cards.len());
            let cards: Vec<String> = req.cards[i..end].iter().map(|&c| gl.card(g, c)).collect();
            let names: Vec<String> = req.cards[i..end].iter().map(|&c| text::card_name(g, c)).collect();
            out.push(OptionInfo { label: names.join(", "), kind: "bundle".into(), cards: Some(cards), ..Default::default() });
            i = end;
        }
    } else if !req.items.is_empty() && req.items.len() == req.option_count as usize {
        // The items are the whole option list (a card reward lists its cards there too).
        for it in &req.items {
            out.push(item(g, gl, it));
        }
    } else {
        // Cards first, then any non-card options.
        for &c in &req.cards {
            out.push(OptionInfo { label: text::card_name(g, c), kind: "card".into(), id: Some(gl.card(g, c)), ..Default::default() });
        }
        for it in &req.items {
            out.push(item(g, gl, it));
        }
    }
    for i in out.len()..req.option_count as usize {
        out.push(OptionInfo { label: format!("#{i}"), kind: "option".into(), ..Default::default() });
    }
    out
}

/// The map's travel options among `legal`.
pub fn travel_options(g: &Game, legal: &[Action]) -> Vec<(Action, OptionInfo)> {
    let map = g.run.as_deref().and_then(|r| r.map.as_ref());
    legal
        .iter()
        .filter_map(|a| match *a {
            Action::Travel { col, row } => {
                let ty = map.and_then(|m| m.get_point(col as i32, row as i32).map(|p| m.p(p).ty));
                let label = ty.map(|t| text::point_type_name(t).to_string()).unwrap_or_else(|| "?".into());
                Some((*a, OptionInfo { label, kind: "map".into(), id: ty.map(id), at: Some([col as i32, row as i32]), ..Default::default() }))
            }
            _ => None,
        })
        .collect()
}
