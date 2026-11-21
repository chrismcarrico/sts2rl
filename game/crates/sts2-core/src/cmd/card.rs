//! Port of `MegaCrit.Sts2.Core.Commands.CardCmd`.

use crate::card;
use crate::cmd::card_pile::{self, AddResult};
use crate::dispatch as hook;
use crate::dotnet::{introsort, Dec};
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::hooks::AutoPlayType;
use crate::registry::{affliction_b, card_b, enchantment_b};
use crate::state::*;
use crate::types::*;

/// `CardCmd.AutoPlay(ctx, card, target, type, skipXCapture)`
pub fn auto_play(cx: &mut Cx, c: CardUid, target: Option<CreatureId>, ty: AutoPlayType, skip_x_capture: bool) -> R {
    let owner = cx.card(c).owner;
    if hook::is_over_or_ending(cx.g) || cx.is_dead(owner.creature()) {
        return Ok(());
    }
    if card::has_keyword(cx.g, c, Keywords::UNPLAYABLE) {
        return move_to_result_pile_without_playing(cx, c);
    }
    if hook::should_play(cx.g, c, ty).is_err() {
        return move_to_result_pile_without_playing(cx, c);
    }
    let mut target = target;
    let tt = card::target_type(cx.g, c);
    if tt == TargetType::AnyEnemy {
        if target.is_none() {
            let enemies = cx.hittable_enemies();
            target = cx.rng(Stream::CombatTargets).next_item(&enemies);
        }
        if target.is_none() {
            return move_to_result_pile_without_playing(cx, c);
        }
    }
    if tt == TargetType::AnyAlly {
        if target.is_none() {
            // `NextItem` over the other living players (none in single player: nothing is drawn).
            let allies = card::living_teammates(cx.g, owner);
            target = cx.rng(Stream::CombatTargets).next_item(&allies);
        }
        if target.is_none() {
            return move_to_result_pile_without_playing(cx, c);
        }
    }
    let (energy, stars) = (cx.pc(owner).energy, cx.pc(owner).stars);
    if cx.card(c).cost.costs_x && !skip_x_capture {
        cx.card_mut(c).cost.captured_x = energy;
    }
    if !skip_x_capture {
        if cx.card(c).def().star_x {
            cx.card_mut(c).last_stars_spent = stars;
        } else {
            let v = card::star_cost_with_modifiers(cx.g, c).max(0);
            cx.card_mut(c).last_stars_spent = v;
        }
    }
    if cx.card(c).pile == PileType::None {
        card_pile::add_to(cx, c, PileType::Play)?;
    }
    hook::before_card_auto_played(cx, c, target, ty)?;
    let resources = ResourceInfo {
        energy_spent: 0,
        energy_value: card::amount_to_spend(cx.g, c),
        stars_spent: 0,
        star_value: card::star_cost_with_modifiers(cx.g, c).max(0),
    };
    card::on_play_wrapper(cx, c, target, true, resources)
}

fn move_to_result_pile_without_playing(cx: &mut Cx, c: CardUid) -> R {
    card_pile::add_to(cx, c, PileType::Play)?;
    card::move_to_result_pile_without_playing(cx, c)
}

/// `CardCmd.Discard(ctx, card)`
pub fn discard(cx: &mut Cx, c: CardUid) -> R {
    discard_and_draw(cx, &[c], 0)
}

/// `CardCmd.Discard(ctx, cards)`
pub fn discard_many(cx: &mut Cx, cards: &[CardUid]) -> R {
    discard_and_draw(cx, cards, 0)
}

/// `CardCmd.DiscardAndDraw(ctx, cardsToDiscard, cardsToDraw)`
pub fn discard_and_draw(cx: &mut Cx, cards: &[CardUid], cards_to_draw: i32) -> R {
    if hook::is_over_or_ending(cx.g) || cards.is_empty() {
        return Ok(());
    }
    let mut sly: Vec<CardUid> = Vec::new();
    for &c in cards {
        if card::is_sly_this_turn(cx.g, c) {
            sly.push(c);
        }
        card_pile::add_to(cx, c, PileType::Discard)?;
        let oc = cx.card(c).owner.creature();
        cx.history_add(Some(oc), HistoryKind::CardDiscarded { card: c });
        hook::after_card_discarded(cx, c)?;
    }
    if cards_to_draw > 0 {
        // `cardsToDiscard.First().Owner`
        let owner = cx.card(cards[0]).owner;
        card_pile::draw(cx, owner, Dec::from_i32(cards_to_draw), false)?;
    }
    for c in sly {
        auto_play(cx, c, None, AutoPlayType::SlyDiscard, false)?;
    }
    Ok(())
}

/// `CardCmd.Exhaust(ctx, card, causedByEthereal)`
pub fn exhaust(cx: &mut Cx, c: CardUid, caused_by_ethereal: bool) -> R {
    if !hook::is_over_or_ending(cx.g) {
        card_pile::add_to(cx, c, PileType::Exhaust)?;
        let oc = cx.card(c).owner.creature();
        cx.history_add(Some(oc), HistoryKind::CardExhausted { card: c });
        hook::after_card_exhausted(cx, c, caused_by_ethereal)?;
    }
    Ok(())
}

/// `CardCmd.Upgrade(card)`
pub fn upgrade(g: &mut Game, c: CardUid) {
    if hook::is_ending(g) {
        return;
    }
    if !g.card(c).is_upgradable() {
        return;
    }
    card::upgrade_internal(g, c);
}

/// `CardCmd.Upgrade(cards)`
pub fn upgrade_many(g: &mut Game, cards: &[CardUid]) {
    for &c in cards {
        upgrade(g, c);
    }
}

/// `CardCmd.Downgrade(card)`
pub fn downgrade(g: &mut Game, c: CardUid) {
    if !hook::is_ending(g) {
        card::downgrade_internal(g, c);
    }
}

/// `EnchantmentModel.CanEnchant(card)`
pub fn can_enchant(g: &Game, id: EnchantmentId, c: CardUid) -> bool {
    let ci = g.card(c);
    if matches!(ci.ty(), CardType::Status | CardType::Curse | CardType::Quest) {
        return false;
    }
    let b = enchantment_b(id);
    if !b.can_enchant_card_type(ci.ty()) {
        return false;
    }
    if ci.pile == PileType::Deck && card::has_keyword(g, c, Keywords::UNPLAYABLE) {
        return false;
    }
    if let Some(e) = &ci.enchant {
        if !id.def().stackable || e.id != id {
            return false;
        }
    }
    b.can_enchant(g, c)
}

/// `CardCmd.Enchant<T>(card, amount)`
pub fn enchant(g: &mut Game, id: EnchantmentId, c: CardUid, amount: Dec) {
    crate::coverage::hit(crate::coverage::Kind::Enchantment, id as usize);
    assert!(can_enchant(g, id, c), "Cannot enchant {:?} with {id:?}.", g.card(c).id);
    if g.card(c).enchant.is_none() {
        g.card_mut(c).enchant = Some(EnchantInst { id, amount: amount.trunc_i32(), disabled: false, state: [0; 2] });
        g.card_hooks = g.card_hooks.union(crate::registry::reg().enchantment_masks[id as usize]);
        let b = enchantment_b(id);
        // EnchantmentModel.ModifyCard
        b.on_enchant(g, c);
        b.recalculate_values(g, c);
    } else {
        let e = g.card_mut(c).enchant.as_mut().expect("enchant");
        assert!(e.id == id, "card already has a different enchantment");
        e.amount += amount.trunc_i32();
    }
}

/// `CardCmd.ClearEnchantment(card)`
pub fn clear_enchantment(g: &mut Game, c: CardUid) {
    g.card_mut(c).enchant = None;
}

/// `AfflictionModel.CanAfflict(card)`
pub fn can_afflict(g: &Game, id: AfflictionId, c: CardUid) -> bool {
    let ci = g.card(c);
    let b = affliction_b(id);
    if !b.can_afflict_card_type(ci.ty()) {
        return false;
    }
    if card::has_keyword(g, c, Keywords::UNPLAYABLE) && !id.def().can_afflict_unplayable {
        return false;
    }
    if let Some(a) = &ci.afflict {
        if !id.def().stackable || a.id != id {
            return false;
        }
    }
    b.can_afflict(g, c)
}

/// `PlayerCombatState.RecalculateCardValues()` of player `p`.
pub fn recalculate_card_values(g: &mut Game, p: PlayerId) {
    for c in g.combat_cards_of(p) {
        if let Some(e) = g.card(c).enchant.as_ref().map(|e| e.id) {
            enchantment_b(e).recalculate_values(g, c);
        }
    }
}

/// `CardCmd.Afflict<T>(card, amount)`: returns whether the card now carries the affliction.
pub fn afflict(cx: &mut Cx, id: AfflictionId, c: CardUid, amount: Dec) -> R<bool> {
    crate::coverage::hit(crate::coverage::Kind::Affliction, id as usize);
    if hook::is_over_or_ending(cx.g) && cx.card(c).pile.is_combat_pile() {
        return Ok(false);
    }
    if !cx.in_combat() || !hook::should_afflict(cx.g, c, id) {
        return Ok(false);
    }
    if !can_afflict(cx.g, id, c) {
        return Ok(false);
    }
    if cx.card(c).afflict.is_none() {
        cx.card_mut(c).afflict = Some(AfflictInst { id, amount: amount.trunc_i32() });
        cx.g.card_hooks = cx.g.card_hooks.union(crate::registry::reg().affliction_masks[id as usize]);
        affliction_b(id).after_applied(cx.g, c);
    } else {
        let a = cx.card_mut(c).afflict.as_mut().expect("affliction");
        assert!(a.id == id, "card already has a different affliction");
        a.amount += amount.trunc_i32();
        let owner = cx.card(c).owner;
        recalculate_card_values(cx.g, owner);
    }
    let oc = cx.card(c).owner.creature();
    cx.history_add(Some(oc), HistoryKind::CardAfflicted { card: c, affliction: id });
    Ok(true)
}

/// `CardCmd.AfflictAndPreview<T>(cards, amount)`: returns the cards that were afflicted.
pub fn afflict_and_preview(cx: &mut Cx, id: AfflictionId, cards: &[CardUid], amount: Dec) -> R<Vec<CardUid>> {
    let mut out = Vec::new();
    for &c in cards {
        if afflict(cx, id, c, amount)? {
            out.push(c);
        }
    }
    Ok(out)
}

/// `CardCmd.ClearAffliction(card)` (`ClearAfflictionInternal`).
pub fn clear_affliction(g: &mut Game, c: CardUid) {
    if let Some(a) = g.card(c).afflict {
        affliction_b(a.id).before_removed(g, c);
        g.card_mut(c).afflict = None;
        let owner = g.card(c).owner;
        recalculate_card_values(g, owner);
    }
}

/// `AfflictionModel.PickRandomTargets(rngSet, cards, count)`
pub fn pick_random_affliction_targets(g: &mut Game, id: AfflictionId, cards: &[CardUid], count: usize) -> Vec<CardUid> {
    let mut list: Vec<CardUid> = cards.iter().copied().filter(|&c| can_afflict(g, id, c)).collect();
    g.rng(Stream::CombatCardGeneration).shuffle(&mut list);
    // `list.RemoveRange(Math.Clamp(list.Count - 1, 0, count), Math.Max(0, list.Count - count))`
    let n = list.len() as i64;
    let start = (n - 1).clamp(0, count as i64) as usize;
    let len = (n - count as i64).max(0) as usize;
    assert!(start + len <= list.len(), "RemoveRange out of bounds");
    list.drain(start..start + len);
    list
}

/// `CardCmd.ApplyKeyword(card, keywords)`
pub fn apply_keyword(g: &mut Game, c: CardUid, k: Keywords) {
    g.card_mut(c).add_keyword(k);
}

/// `CardCmd.RemoveKeyword(card, keywords)`
pub fn remove_keyword(g: &mut Game, c: CardUid, k: Keywords) {
    g.card_mut(c).remove_keyword(k);
}

/// `CardCmd.ApplySingleTurnSly(card)`
pub fn apply_single_turn_sly(g: &mut Game, c: CardUid) {
    g.card_mut(c).single_turn_sly = true;
}

/// `CardCmd.Transform(original, replacement)`: `replacement` must be a freshly created, pile-less card.
pub fn transform(cx: &mut Cx, original: CardUid, replacement: CardUid) -> R<Option<AddResult>> {
    Ok(transform_many(cx, &[(original, replacement)])?.into_iter().next())
}

/// `CardCmd.Transform(transformations, rng)` with replacements already resolved.
pub fn transform_many(cx: &mut Cx, pairs: &[(CardUid, CardUid)]) -> R<Vec<AddResult>> {
    if hook::is_ending(cx.g) || pairs.is_empty() {
        return Ok(Vec::new());
    }
    // `combatState = transformationsArr[0].Original.CombatState`
    let combat_state = cx.card(pairs[0].0).pile.is_combat_pile();
    // (original, pile, index, replacement)
    let mut data: Vec<(CardUid, PileType, usize, CardUid)> = Vec::with_capacity(pairs.len());
    for &(original, replacement) in pairs {
        assert!(card::is_transformable(cx.g, original), "Can't transform {:?} because it's un-transformable.", cx.card(original).id);
        let pile = cx.card(original).pile;
        assert!(pile != PileType::None, "Can't transform a card with no pile.");
        let index = card_pile::pile_cards(cx.g, cx.card(original).owner, pile).iter().position(|c| *c == original).expect("card in its pile");
        card_pile::remove_from_current_pile(cx.g, original);
        data.push((original, pile, index, replacement));
    }
    introsort::sort_by(&mut data, |a, b| (a.1 as u8).cmp(&(b.1 as u8)).then(a.2.cmp(&b.2)));
    let mut results = Vec::with_capacity(data.len());
    for &(original, pile, index, replacement) in &data {
        let mut replacement = replacement;
        if pile == PileType::Deck {
            replacement = crate::run::modify_card_being_added_to_deck(cx, replacement)?;
            let floor = cx.total_floor;
            cx.card_mut(replacement).floor_added = floor;
            card_pile::pile_add_internal(cx.g, replacement, pile, -1);
        } else {
            card_pile::pile_add_internal(cx.g, replacement, pile, index as i32);
            let oc = cx.card(replacement).owner.creature();
            cx.history_add(Some(oc), HistoryKind::CardGenerated { card: replacement, by_player: true });
            hook::after_card_entered_combat(cx, replacement)?;
        }
        hook::after_card_changed_piles_in(cx, combat_state, replacement, pile, None)?;
        let rid = cx.card(replacement).id;
        card_b(rid).after_transformed_to(cx.g, replacement);
        let _ = original;
        results.push(AddResult { card: replacement, success: true, old_pile: PileType::None });
    }
    for (k, r) in results.iter().enumerate() {
        if r.success && cx.card(r.card).pile.is_combat_pile() {
            let owner = cx.card(r.card).owner;
            hook::after_card_generated_for_combat(cx, r.card, Some(owner))?;
        }
        card_pile::remove_from_state(cx.g, data[k].0);
    }
    Ok(results)
}

/// `CardCmd.TransformTo<T>(card)`: a new `T` created through the run state replaces `card`.
pub fn transform_to(cx: &mut Cx, original: CardUid, id: CardId) -> R {
    let replacement = crate::run::create_card(cx.g, cx.card(original).owner, id);
    transform(cx, original, replacement)?;
    Ok(())
}

/// `CardCmd.TransformToRandom(card, rng)` out of combat: `new CardTransformation(original).GetReplacement(rng)`, then `Transform`.
pub fn transform_to_random(cx: &mut Cx, original: CardUid, rng: crate::run::types::RngSel) -> R {
    let replacement = crate::run::with_rng(cx.g, rng, |g, r| crate::factory::create_random_card_for_transform(g, original, false, r));
    transform(cx, original, replacement)?;
    Ok(())
}
