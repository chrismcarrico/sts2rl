//! Port of `MegaCrit.Sts2.Core.Commands.CardPileCmd`.

use crate::cmd::card as card_cmd;
use crate::combat;
use crate::dispatch as hook;
use crate::dotnet::{introsort, Dec};
use crate::exec::{Cx, LogEvent, R};
use crate::gen::*;
use crate::state::*;
use crate::types::*;

/// `CardPileAddResult`
#[derive(Clone, Copy, Debug)]
pub struct AddResult {
    pub card: CardUid,
    pub success: bool,
    pub old_pile: PileType,
}

// ---- pile internals

/// `CardModel.RemoveFromCurrentPile()`
pub fn remove_from_current_pile(g: &mut Game, card: CardUid) {
    let (pile, owner) = (g.card(card).pile, g.card(card).owner);
    match pile {
        PileType::None => {}
        // A pile holds a card at most once.
        PileType::Deck => remove_first(&mut g.player_mut(owner).deck, card),
        p => {
            if let Some(c) = g.combat.as_deref_mut() {
                remove_first(c.pcs[owner.idx()].pile_mut(p), card);
            }
        }
    }
    g.card_mut(card).pile = PileType::None;
}

#[inline]
fn remove_first(v: &mut Vec<CardUid>, card: CardUid) {
    if let Some(i) = v.iter().position(|c| *c == card) {
        v.remove(i);
    }
}

/// `CardPile.AddInternal(card, index)` on a pile of the card's owner; `index < 0` appends
/// (bottom), 0 is the top.
pub fn pile_add_internal(g: &mut Game, card: CardUid, pile: PileType, index: i32) {
    let owner = g.card(card).owner;
    let v = if pile == PileType::Deck { &mut g.player_mut(owner).deck } else { g.pc_mut(owner).pile_mut(pile) };
    debug_assert!(!v.contains(&card), "Card pile already contains {card:?}");
    if index >= 0 {
        v.insert(index as usize, card);
    } else {
        v.push(card);
    }
    g.card_mut(card).pile = pile;
}

/// `CardModel.RemoveFromState()`
pub fn remove_from_state(g: &mut Game, card: CardUid) {
    remove_from_current_pile(g, card);
    g.card_mut(card).removed = true;
}

/// Player `p`'s pile `pile` (`PileType.GetPile(player)`).
pub fn pile_cards(g: &Game, p: PlayerId, pile: PileType) -> &[CardUid] {
    if pile == PileType::Deck {
        &g.player(p).deck
    } else {
        g.pc(p).pile(pile)
    }
}

// ---- commands

/// `CardPileCmd.RemoveFromDeck(cards)`
pub fn remove_from_deck(cx: &mut Cx, cards: &[CardUid]) -> R {
    for &card in cards {
        assert!(cx.card(card).pile == PileType::Deck, "You cannot remove a card that is not in the deck.");
        hook::before_card_removed(cx, card)?;
        remove_from_state(cx.g, card);
        cx.g.free_card(card);
    }
    Ok(())
}

/// `CardPileCmd.RemoveFromDeck(card)` for a card the caller keeps a reference to (a stolen
/// card that may come back): the card leaves the deck but stays allocated.
pub fn remove_from_deck_keeping(cx: &mut Cx, card: CardUid) -> R {
    assert!(cx.card(card).pile == PileType::Deck, "You cannot remove a card that is not in the deck.");
    hook::before_card_removed(cx, card)?;
    remove_from_state(cx.g, card);
    Ok(())
}

/// `CardPileCmd.RemoveFromCombat(cards)`
pub fn remove_from_combat(cx: &mut Cx, cards: &[CardUid]) -> R {
    if cards.is_empty() {
        return Ok(());
    }
    let mut old: Vec<(CardUid, PileType)> = Vec::with_capacity(cards.len());
    for &card in cards {
        let p = cx.card(card).pile;
        assert!(p.is_combat_pile(), "Card must be in a combat pile for it to be removed");
        old.push((card, p));
        remove_from_current_pile(cx.g, card);
    }
    for (card, p) in old {
        // `combatState = cards.First().CombatState`, read while the cards were still in their piles.
        hook::after_card_changed_piles_in(cx, true, card, p, None)?;
        remove_from_state(cx.g, card);
    }
    Ok(())
}

/// `CardPileCmd.AddGeneratedCardsToCombat(cards, newPileType, creator, position)` with the cards'
/// owner as the creator: `by_player` is whether `creator` was non-null (the player generated it).
pub fn add_generated_cards_to_combat(cx: &mut Cx, cards: &[CardUid], new_pile: PileType, by_player: bool, position: CardPilePosition) -> R<Vec<AddResult>> {
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    let creator = by_player.then(|| cx.card(cards[0]).owner);
    add_generated_cards_to_combat_by(cx, cards, new_pile, creator, position)
}

/// `CardPileCmd.AddGeneratedCardsToCombat(cards, newPileType, creator, position)` with an explicit
/// creator: a player can generate cards for a teammate (GlimpseBeyond, Largesse).
pub fn add_generated_cards_to_combat_by(cx: &mut Cx, cards: &[CardUid], new_pile: PileType, creator: Option<PlayerId>, position: CardPilePosition) -> R<Vec<AddResult>> {
    let by_player = creator.is_some();
    if cards.is_empty() || !hook::in_progress(cx.g) {
        return Ok(Vec::new());
    }
    assert!(cards.iter().all(|c| cx.card(*c).pile == PileType::None), "You are not allowed to generate cards that already have a pile");
    assert!(new_pile.is_combat_pile(), "You are not allowed to added generated cards to a non combat pile");
    let mut results = Vec::with_capacity(cards.len());
    for &card in cards {
        // `CardGeneratedEntry.Creator`: the history entry's actor is the creator's creature.
        let actor = creator.unwrap_or(cx.card(card).owner).creature();
        cx.history_add(Some(actor), HistoryKind::CardGenerated { card, by_player });
        results.push(add(cx, card, new_pile, position, None)?);
        hook::after_card_generated_for_combat(cx, card, creator)?;
    }
    Ok(results)
}

pub fn add_generated_card_to_combat(cx: &mut Cx, card: CardUid, new_pile: PileType, by_player: bool, position: CardPilePosition) -> R<Option<AddResult>> {
    Ok(add_generated_cards_to_combat(cx, &[card], new_pile, by_player, position)?.into_iter().next())
}

/// `CardPileCmd.Add(card, newPileType, position, clonedBy)`
pub fn add(cx: &mut Cx, card: CardUid, new_pile: PileType, position: CardPilePosition, cloned_by: Option<ModelRef>) -> R<AddResult> {
    // One card: no result list to allocate.
    let mut result = [AddResult { card, success: false, old_pile: PileType::None }];
    add_core(cx, &[card], &mut result, new_pile, position, cloned_by)?;
    Ok(result[0])
}

/// `CardPileCmd.Add(card, newPileType)` with the default position (bottom).
pub fn add_to(cx: &mut Cx, card: CardUid, new_pile: PileType) -> R<AddResult> {
    add(cx, card, new_pile, CardPilePosition::Bottom, None)
}

/// `CardPileCmd.Add(cards, newPile, position, clonedBy)`
pub fn add_many(cx: &mut Cx, cards: &[CardUid], new_pile: PileType, position: CardPilePosition, cloned_by: Option<ModelRef>) -> R<Vec<AddResult>> {
    let mut results: Vec<AddResult> = cards.iter().map(|&card| AddResult { card, success: false, old_pile: PileType::None }).collect();
    add_core(cx, cards, &mut results, new_pile, position, cloned_by)?;
    Ok(results)
}

/// The body of `CardPileCmd.Add`; `results` has one slot per card.
fn add_core(cx: &mut Cx, cards: &[CardUid], results: &mut [AddResult], new_pile: PileType, position: CardPilePosition, cloned_by: Option<ModelRef>) -> R {
    if cards.is_empty() {
        return Ok(());
    }
    if new_pile.is_combat_pile() && hook::is_ending(cx.g) {
        for (r, &c) in results.iter_mut().zip(cards) {
            *r = AddResult { card: c, success: false, old_pile: cx.card(c).pile };
        }
        return Ok(());
    }
    for (r, &c) in results.iter_mut().zip(cards) {
        let ci = cx.card(c);
        let old_pile = ci.pile;
        let owner = cx.creature(ci.owner.creature());
        let fail = ci.removed || owner.is_dead() || (old_pile.is_combat_pile() && !owner.in_combat);
        *r = AddResult { card: c, success: !fail, old_pile };
    }
    let mut prevented: Vec<(ModelRef, CardUid)> = Vec::new();
    if new_pile == PileType::Deck {
        for r in results.iter_mut() {
            if !r.success {
                continue;
            }
            match hook::should_add_to_deck(cx.g, r.card) {
                Ok(()) => {
                    let floor = cx.total_floor;
                    cx.card_mut(r.card).floor_added = floor;
                }
                Err(preventer) => {
                    r.success = false;
                    prevented.push((preventer, r.card));
                }
            }
        }
    }
    for (preventer, c) in prevented {
        hook::after_add_to_deck_prevented(cx, preventer, c)?;
    }
    if new_pile.is_combat_pile() && !hook::in_progress(cx.g) {
        return Ok(());
    }
    if !results.iter().any(|r| r.success) {
        return Ok(());
    }
    for i in 0..results.len() {
        let r = results[i];
        if !r.success {
            continue;
        }
        let mut card = r.card;
        let mut target = new_pile;
        let owner = cx.card(card).owner;
        let full_hand_add = target == PileType::Hand && cx.pc(owner).hand.len() >= MAX_CARDS_IN_HAND;
        if full_hand_add {
            target = PileType::Discard;
        }
        if r.old_pile != PileType::None {
            remove_from_current_pile(cx.g, card);
        } else if target == PileType::Deck {
            card = crate::run::modify_card_being_added_to_deck(cx, card)?;
            results[i].card = card;
        }
        let index = match position {
            CardPilePosition::Bottom => -1,
            CardPilePosition::Top => 0,
            CardPilePosition::Random => {
                let n = pile_cards(cx.g, owner, target).len() as i32;
                cx.rng(Stream::Shuffle).next_int(n + 1)
            }
            CardPilePosition::None => panic!("position"),
        };
        pile_add_internal(cx.g, card, target, index);
        cx.log(LogEvent::CardMoved { card, from: r.old_pile, to: target });
        if r.old_pile == PileType::None && target.is_combat_pile() {
            hook::after_card_entered_combat(cx, card)?;
        }
    }
    for r in results.iter() {
        if r.success {
            hook::after_card_changed_piles(cx, r.card, r.old_pile, cloned_by)?;
        }
    }
    Ok(())
}

/// `CardPileCmd.AddDuringManualCardPlay(card)`
pub fn add_during_manual_card_play(cx: &mut Cx, card: CardUid) -> R {
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    let old = cx.card(card).pile;
    remove_from_current_pile(cx.g, card);
    pile_add_internal(cx.g, card, PileType::Play, -1);
    hook::after_card_changed_piles(cx, card, old, None)
}

fn draw_is_possible(g: &Game, p: PlayerId) -> bool {
    let c = g.pc(p);
    if c.draw.len() + c.discard.len() == 0 {
        return false;
    }
    if c.hand.len() >= MAX_CARDS_IN_HAND {
        return false;
    }
    true
}

/// `CardPileCmd.Draw(ctx, player)`: draws one card.
pub fn draw_one(cx: &mut Cx, p: PlayerId) -> R<Option<CardUid>> {
    Ok(draw(cx, p, Dec::ONE, false)?.into_iter().next())
}

/// `CardPileCmd.Draw(ctx, count, player, fromHandDraw)`
pub fn draw(cx: &mut Cx, p: PlayerId, count: Dec, from_hand_draw: bool) -> R<Vec<CardUid>> {
    if hook::is_over_or_ending(cx.g) {
        return Ok(Vec::new());
    }
    if let Err(modifier) = hook::should_draw(cx.g, p, from_hand_draw) {
        hook::after_preventing_draw(cx, modifier)?;
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    let requested = if count > Dec::ZERO { count.ceil().trunc_i32() } else { 0 };
    if requested == 0 {
        return Ok(result);
    }
    let mut room = MAX_CARDS_IN_HAND.saturating_sub(cx.pc(p).hand.len());
    if room == 0 {
        return Ok(result);
    }
    for _ in 0..requested {
        if room == 0 {
            break;
        }
        if hook::is_over_or_ending(cx.g) {
            break;
        }
        if !draw_is_possible(cx.g, p) {
            break;
        }
        shuffle_if_necessary(cx, p)?;
        if !draw_is_possible(cx.g, p) {
            break;
        }
        let Some(&card) = cx.pc(p).draw.first() else { break };
        if cx.pc(p).hand.len() >= MAX_CARDS_IN_HAND {
            break;
        }
        result.push(card);
        crate::coverage::passive_card(cx.card(card).id);
        add_to(cx, card, PileType::Hand)?;
        cx.history_add(Some(p.creature()), HistoryKind::CardDrawn { card, from_hand_draw });
        cx.log(LogEvent::CardDrawn { card });
        hook::after_card_drawn(cx, card, from_hand_draw)?;
        room = MAX_CARDS_IN_HAND.saturating_sub(cx.pc(p).hand.len());
    }
    Ok(result)
}

/// `List<CardModel>.StableShuffle(rng)`: introsort by (ModelId ordinal, upgrade level), then Fisher-Yates.
pub fn stable_shuffle_cards(g: &mut Game, list: &mut [CardUid], stream: Stream) {
    {
        let cards = &g.cards;
        introsort::sort_by(list, |a, b| {
            let (ca, cb) = (&cards[a.idx()], &cards[b.idx()]);
            if a == b {
                return std::cmp::Ordering::Equal;
            }
            ca.id.sort_rank().cmp(&cb.id.sort_rank()).then(ca.upgrade.cmp(&cb.upgrade))
        });
    }
    g.rng(stream).shuffle(list);
}

/// `CardPileCmd.Shuffle(ctx, player)`
pub fn shuffle(cx: &mut Cx, p: PlayerId) -> R {
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    let mut list: Vec<CardUid> = cx.pc(p).discard.clone();
    let draw_pile_cards: Vec<CardUid> = cx.pc(p).draw.clone();
    list.extend(draw_pile_cards.iter().copied());
    stable_shuffle_cards(cx.g, &mut list, Stream::Shuffle);
    // `Hook.ModifyShuffleOrder` reorders the pending list (`shuffle_scratch`). It runs while the
    // old draw-pile cards are still in the draw pile, so they (and their enchantments) listen too.
    cx.pc_mut(p).shuffle_scratch = list;
    hook::modify_shuffle_order(cx, p, false)?;
    let list = std::mem::take(&mut cx.pc_mut(p).shuffle_scratch);
    for &c in &draw_pile_cards {
        cx.pc_mut(p).draw.retain(|x| *x != c);
        cx.card_mut(c).pile = PileType::None;
    }
    cx.log(LogEvent::Shuffled);
    for card in list {
        if !draw_pile_cards.contains(&card) {
            add_to(cx, card, PileType::Draw)?;
            if hook::is_over_or_ending(cx.g) {
                return Ok(());
            }
        } else {
            pile_add_internal(cx.g, card, PileType::Draw, -1);
        }
    }
    if !hook::is_over_or_ending(cx.g) {
        hook::after_shuffle(cx, p)?;
    }
    Ok(())
}

/// `CardPileCmd.ShuffleIfNecessary`
pub fn shuffle_if_necessary(cx: &mut Cx, p: PlayerId) -> R {
    let c = cx.pc(p);
    if c.draw.is_empty() && !c.discard.is_empty() {
        shuffle(cx, p)?;
    }
    Ok(())
}

/// `CardPileCmd.AutoPlayFromDrawPile(ctx, player, count, position, forceExhaust)`
pub fn auto_play_from_draw_pile(cx: &mut Cx, p: PlayerId, count: i32, position: CardPilePosition, force_exhaust: bool) -> R {
    if hook::is_over_or_ending(cx.g) {
        return Ok(());
    }
    let mut cards = Vec::with_capacity(count.max(0) as usize);
    for _ in 0..count {
        shuffle_if_necessary(cx, p)?;
        let pick = match position {
            CardPilePosition::Bottom => cx.pc(p).draw.last().copied(),
            CardPilePosition::Top => cx.pc(p).draw.first().copied(),
            CardPilePosition::Random => {
                let pile = cx.pc(p).draw.clone();
                cx.rng(Stream::CombatCardSelection).next_item(&pile)
            }
            CardPilePosition::None => panic!("position"),
        };
        let Some(card) = pick else { break };
        cards.push(card);
        add_to(cx, card, PileType::Play)?;
    }
    for card in cards {
        if cx.is_dead(p.creature()) {
            break;
        }
        cx.card_mut(card).exhaust_on_next_play = force_exhaust;
        card_cmd::auto_play(cx, card, None, crate::hooks::AutoPlayType::Default, false)?;
    }
    Ok(())
}

/// `CardPileCmd.AddToCombatAndPreview<T>(target, pileType, count, creator, position)`:
/// creates `count` copies of `id` for player `p` and adds them to a combat pile.
pub fn add_to_combat_and_preview(cx: &mut Cx, p: PlayerId, id: CardId, pile: PileType, count: i32, by_player: bool, position: CardPilePosition) -> R<Vec<AddResult>> {
    let mut out = Vec::new();
    if cx.is_dead(p.creature()) {
        return Ok(out);
    }
    for _ in 0..count {
        if !cx.in_combat() {
            continue;
        }
        let card = combat::create_card(cx.g, p, id);
        if let Some(r) = add_generated_card_to_combat(cx, card, pile, by_player, position)? {
            out.push(r);
        }
    }
    Ok(out)
}

/// `CardPileCmd.AddCursesToDeck(curses, owner)`
pub fn add_curses_to_deck(cx: &mut Cx, p: PlayerId, curses: &[CardId]) -> R<Vec<AddResult>> {
    let mut results = Vec::new();
    for &id in curses {
        assert!(id.def().ty == CardType::Curse, "{id:?} is not a curse");
        let card = crate::run::create_card(cx.g, p, id);
        results.push(add_to(cx, card, PileType::Deck)?);
    }
    Ok(results)
}

/// `CardPileCmd.AddCurseToDeck<T>(owner)`
pub fn add_curse_to_deck(cx: &mut Cx, p: PlayerId, id: CardId) -> R<Option<CardUid>> {
    Ok(add_curses_to_deck(cx, p, &[id])?.first().map(|r| r.card))
}
