//! Port of the gameplay parts of `CardModel`, `CardEnergyCost` and the resource checks in
//! `PlayerCombatState`.

use crate::cmd::{card as card_cmd, card_pile};
use crate::combat;
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{Cx, LogEvent, R};
use crate::hooks::AutoPlayType;
use crate::registry::{affliction_b, card_b, enchantment_b};
use crate::state::*;
use crate::types::*;

// ------------------------------------------------------------------ keywords / target

/// `CardModel.Keywords` (local keywords plus global modifications while in combat).
pub fn keywords(g: &Game, card: CardUid) -> Keywords {
    let c = g.card(card);
    if c.pile.is_combat_pile() && g.in_combat() {
        hook::modify_keywords_in_combat(g, card, c.keywords)
    } else {
        c.keywords
    }
}

#[inline]
pub fn has_keyword(g: &Game, card: CardUid, k: Keywords) -> bool {
    keywords(g, card).contains(k)
}

/// `ShouldRetainThisTurn`
pub fn should_retain_this_turn(g: &Game, card: CardUid) -> bool {
    has_keyword(g, card, Keywords::RETAIN) || g.card(card).single_turn_retain
}

/// `IsSlyThisTurn`
pub fn is_sly_this_turn(g: &Game, card: CardUid) -> bool {
    has_keyword(g, card, Keywords::SLY) || g.card(card).single_turn_sly
}

/// `CardModel.TargetType`
pub fn target_type(g: &Game, card: CardUid) -> TargetType {
    card_b(g.card(card).id).target_type(g, card)
}

/// `IsRemovable`
pub fn is_removable(g: &Game, card: CardUid) -> bool {
    !has_keyword(g, card, Keywords::ETERNAL)
}

/// `IsTransformable`
pub fn is_transformable(g: &Game, card: CardUid) -> bool {
    if !is_removable(g, card) {
        return g.card(card).pile != PileType::Deck;
    }
    true
}

// ------------------------------------------------------------------ energy cost

/// `CardEnergyCost.GetWithModifiers(CostModifiers)`
pub fn cost_with_modifiers(g: &Game, card: CardUid, local: bool, global: bool) -> i32 {
    let c = g.card(card);
    let mut num = c.cost.base;
    if c.cost.base < 0 || c.cost.costs_x {
        return num;
    }
    if local {
        for m in &c.cost.mods {
            num = m.modify(num);
        }
    }
    if global && c.pile.is_combat_pile() && g.in_combat() {
        num = hook::modify_energy_cost_in_combat(g, card, Dec::from_i32(num)).trunc_i32();
    }
    num.max(0)
}

/// `GetWithModifiers(CostModifiers.All)`
#[inline]
pub fn cost(g: &Game, card: CardUid) -> i32 {
    cost_with_modifiers(g, card, true, true)
}

/// `CardEnergyCost.GetAmountToSpend()`
pub fn amount_to_spend(g: &Game, card: CardUid) -> i32 {
    if g.card(card).cost.costs_x {
        return g.combat.as_deref().map_or(0, |c| c.pcs[g.card(card).owner.idx()].energy);
    }
    cost(g, card).max(0)
}

/// `CardEnergyCost.GetResolved()`
pub fn cost_resolved(g: &Game, card: CardUid) -> i32 {
    let c = g.card(card);
    if c.cost.costs_x {
        return c.cost.captured_x;
    }
    cost(g, card).max(0)
}

impl EnergyCost {
    fn push(&mut self, amount: i32, kind: CostKind, expire_turn: bool, expire_played: bool, reduce_only: bool) {
        self.mods.push(CostMod { amount, kind, expire_turn, expire_played, reduce_only });
    }
    fn can_set(&self, cost: i32) -> bool {
        cost != 0 || self.canonical >= 0
    }
    pub fn set_until_played(&mut self, cost: i32, reduce_only: bool) {
        if self.can_set(cost) {
            self.push(cost, CostKind::Absolute, false, true, reduce_only);
        }
    }
    pub fn set_this_turn_or_until_played(&mut self, cost: i32, reduce_only: bool) {
        if self.can_set(cost) {
            self.push(cost, CostKind::Absolute, true, true, reduce_only);
        }
    }
    pub fn set_this_turn(&mut self, cost: i32, reduce_only: bool) {
        if self.can_set(cost) {
            self.push(cost, CostKind::Absolute, true, false, reduce_only);
        }
    }
    pub fn set_this_combat(&mut self, cost: i32, reduce_only: bool) {
        if self.can_set(cost) {
            self.push(cost, CostKind::Absolute, false, false, reduce_only);
        }
    }
    pub fn add_until_played(&mut self, amount: i32, reduce_only: bool) {
        if amount != 0 {
            self.push(amount, CostKind::Relative, false, true, reduce_only);
        }
    }
    pub fn add_this_turn_or_until_played(&mut self, amount: i32, reduce_only: bool) {
        if amount != 0 {
            self.push(amount, CostKind::Relative, true, true, reduce_only);
        }
    }
    pub fn add_this_turn(&mut self, amount: i32) {
        if amount != 0 {
            self.push(amount, CostKind::Relative, true, false, false);
        }
    }
    pub fn add_this_combat(&mut self, amount: i32) {
        if amount != 0 {
            self.push(amount, CostKind::Relative, false, false, false);
        }
    }
    /// Returns true if anything was removed.
    pub fn end_of_turn_cleanup(&mut self) -> bool {
        let n = self.mods.len();
        self.mods.retain(|m| !m.expire_turn);
        self.mods.len() != n
    }
    pub fn after_card_played_cleanup(&mut self) -> bool {
        let n = self.mods.len();
        self.mods.retain(|m| !m.expire_played);
        self.mods.len() != n
    }
    /// `UpgradeBy(addend)`
    pub fn upgrade_by(&mut self, addend: i32) {
        if self.costs_x || addend == 0 {
            return;
        }
        let old = self.base;
        let new = (self.base + addend).max(0);
        if new < old {
            for m in self.mods.iter_mut() {
                if m.kind == CostKind::Absolute && m.amount > new {
                    m.amount = new;
                }
            }
        }
        self.base = new;
    }
    pub fn has_local_modifiers(&self) -> bool {
        !self.mods.is_empty()
    }
}

impl CardInst {
    /// `SetToFreeThisTurn()`
    pub fn set_to_free_this_turn(&mut self) {
        self.cost.set_this_turn_or_until_played(0, false);
        self.set_star_cost_this_turn(0);
    }
    /// `SetToFreeThisCombat()`
    pub fn set_to_free_this_combat(&mut self) {
        self.cost.set_this_combat(0, false);
        self.set_star_cost_this_combat(0);
    }
    pub fn set_star_cost_until_played(&mut self, cost: i32) {
        self.temp_star_costs.push(TempStarCost { cost: cost.max(0), clears_turn_end: false, clears_when_played: true });
    }
    pub fn set_star_cost_this_turn(&mut self, cost: i32) {
        self.temp_star_costs.push(TempStarCost { cost: cost.max(0), clears_turn_end: true, clears_when_played: true });
    }
    pub fn set_star_cost_this_combat(&mut self, cost: i32) {
        self.temp_star_costs.push(TempStarCost { cost: cost.max(0), clears_turn_end: false, clears_when_played: false });
    }
    /// `GetStarCostThisCombat()`
    pub fn star_cost_this_combat(&self) -> i32 {
        self.temp_star_costs.iter().find(|c| !c.clears_turn_end && !c.clears_when_played).map_or(self.base_star_cost, |c| c.cost)
    }
    /// `UpgradeStarCostBy(addend)`
    pub fn upgrade_star_cost_by(&mut self, addend: i32) {
        assert!(!self.def().star_x, "UpgradeStarCostBy called on a card which has star cost X.");
        if addend == 0 {
            return;
        }
        let old = self.base_star_cost;
        self.base_star_cost += addend;
        if self.base_star_cost < old {
            let b = self.base_star_cost;
            self.temp_star_costs.retain(|c| c.cost <= b);
        }
    }
    /// `EndOfTurnCleanup()`
    pub fn end_of_turn_cleanup(&mut self) {
        self.exhaust_on_next_play = false;
        self.single_turn_retain = false;
        self.single_turn_sly = false;
        self.cost.end_of_turn_cleanup();
        self.temp_star_costs.retain(|c| !c.clears_turn_end);
    }
    pub fn add_keyword(&mut self, k: Keywords) {
        self.keywords |= k;
    }
    pub fn remove_keyword(&mut self, k: Keywords) {
        self.keywords -= k;
    }
}

/// `GetStarCostWithModifiers()`
pub fn star_cost_with_modifiers(g: &Game, card: CardUid) -> i32 {
    let c = g.card(card);
    if c.def().star_x {
        return g.combat.as_deref().map_or(0, |cb| cb.pcs[g.card(card).owner.idx()].stars);
    }
    if c.pile.is_combat_pile() && g.in_combat() {
        return hook::modify_star_cost(g, card, Dec::from_i32(c.current_star_cost())).trunc_i32();
    }
    c.current_star_cost()
}

/// `CostsEnergyOrStars(includeGlobalModifiers)`
pub fn costs_energy_or_stars(g: &Game, card: CardUid, include_global: bool) -> bool {
    let c = g.card(card);
    if include_global {
        if !c.cost.costs_x && cost(g, card) > 0 {
            return true;
        }
        if !c.def().star_x && star_cost_with_modifiers(g, card) > 0 {
            return true;
        }
        false
    } else {
        cost_with_modifiers(g, card, true, false) > 0 || c.current_star_cost() > 0
    }
}

/// `ResolveEnergyXValue()`
pub fn resolve_energy_x_value(g: &Game, card: CardUid) -> i32 {
    let c = g.card(card);
    assert!(c.cost.costs_x, "This card does not have an X-cost.");
    hook::modify_x_value(g, card, c.cost.captured_x)
}

/// `ResolveStarXValue()`
pub fn resolve_star_x_value(g: &Game, card: CardUid) -> i32 {
    let c = g.card(card);
    assert!(c.def().star_x, "This card does not have an X-cost.");
    hook::modify_x_value(g, card, c.last_stars_spent)
}

/// `GetEnchantedReplayCount()`
pub fn enchanted_replay_count(g: &Game, card: CardUid) -> i32 {
    let c = g.card(card);
    match &c.enchant {
        Some(e) => enchantment_b(e.id).enchant_play_count(g, card, c.base_replay_count),
        None => c.base_replay_count,
    }
}

// ------------------------------------------------------------------ playability

bitflags::bitflags! {
    /// `UnplayableReason`
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Unplayable: u8 {
        const HAS_UNPLAYABLE_KEYWORD = 2;
        const BLOCKED_BY_HOOK = 4;
        const BLOCKED_BY_CARD_LOGIC = 8;
        const ENERGY_COST_TOO_HIGH = 0x10;
        const STAR_COST_TOO_HIGH = 0x20;
        const NO_LIVING_ALLIES = 0x40;
    }
}

/// `PlayerCombatState.HasEnoughResourcesFor`
pub fn resource_shortfall(g: &Game, card: CardUid) -> Unplayable {
    let pc = g.pc(g.card(card).owner);
    let mut energy_needed = cost(g, card).max(0);
    let mut stars_needed = star_cost_with_modifiers(g, card).max(0);
    if energy_needed > pc.energy && g.card(card).pile.is_combat_pile() && hook::should_pay_excess_energy_cost_with_stars(g) {
        stars_needed += (energy_needed - pc.energy) * 2;
        energy_needed = pc.energy;
    }
    let mut r = Unplayable::empty();
    if energy_needed > pc.energy {
        r |= Unplayable::ENERGY_COST_TOO_HIGH;
    }
    if stars_needed > pc.stars {
        r |= Unplayable::STAR_COST_TOO_HIGH;
    }
    r
}

/// `CardModel.CanPlay(out reason, out preventer)`
pub fn unplayable_reason(g: &Game, card: CardUid) -> Unplayable {
    if !g.in_combat() {
        return Unplayable::BLOCKED_BY_CARD_LOGIC;
    }
    let mut reason = Unplayable::empty();
    if has_keyword(g, card, Keywords::UNPLAYABLE) {
        reason |= Unplayable::HAS_UNPLAYABLE_KEYWORD;
    }
    reason |= resource_shortfall(g, card);
    if target_type(g, card) == TargetType::AnyAlly && living_teammates(g, g.card(card).owner).is_empty() {
        reason |= Unplayable::NO_LIVING_ALLIES;
    }
    if hook::should_play(g, card, AutoPlayType::None).is_err() {
        reason |= Unplayable::BLOCKED_BY_HOOK;
    }
    if !card_b(g.card(card).id).is_playable(g, card) {
        reason |= Unplayable::BLOCKED_BY_CARD_LOGIC;
    }
    reason
}

/// `CardModel.CanPlay()`
#[inline]
pub fn can_play(g: &Game, card: CardUid) -> bool {
    unplayable_reason(g, card).is_empty()
}

/// `CardModel.IsValidTarget(target)`
pub fn is_valid_target(g: &Game, card: CardUid, target: Option<CreatureId>) -> bool {
    let tt = target_type(g, card);
    match target {
        None => tt != TargetType::AnyEnemy && tt != TargetType::AnyAlly,
        Some(t) => {
            if !g.is_alive(t) {
                return false;
            }
            match tt {
                TargetType::AnyEnemy => g.creature(t).side != CombatSide::Player,
                TargetType::AnyAlly => g.creature(t).side == CombatSide::Player,
                _ => false,
            }
        }
    }
}

/// `CanPlayTargeting(target)`
pub fn can_play_targeting(g: &Game, card: CardUid, target: Option<CreatureId>) -> bool {
    is_valid_target(g, card, target) && can_play(g, card)
}

// ------------------------------------------------------------------ playing

/// `CardModel.SpendResources()`: returns `(energySpent, starsSpent)`.
pub fn spend_resources(cx: &mut Cx, card: CardUid) -> R<(i32, i32)> {
    let owner = cx.card(card).owner;
    let energy = cx.pc(owner).energy;
    let mut energy_to_spend = amount_to_spend(cx.g, card);
    let mut stars_to_spend = star_cost_with_modifiers(cx.g, card).max(0);
    if energy_to_spend > energy && hook::should_pay_excess_energy_cost_with_stars(cx.g) {
        stars_to_spend += (energy_to_spend - energy) * 2;
        energy_to_spend = energy;
    }
    // SpendEnergy
    if cx.card(card).cost.costs_x {
        cx.card_mut(card).cost.captured_x = energy_to_spend;
    }
    if energy_to_spend > 0 {
        cx.history_add(Some(owner.creature()), HistoryKind::EnergySpent { amount: energy_to_spend });
        combat::lose_energy(cx, owner, Dec::from_i32(energy_to_spend.max(0)));
    }
    hook::after_energy_spent(cx, card, energy_to_spend)?;
    // SpendStars
    cx.card_mut(card).last_stars_spent = stars_to_spend;
    if stars_to_spend > 0 {
        combat::lose_stars(cx, owner, Dec::from_i32(stars_to_spend));
        hook::after_stars_spent(cx, owner, stars_to_spend)?;
    }
    Ok((energy_to_spend, stars_to_spend))
}

/// `GetResultPileTypeForCardPlay()` (clears `ExhaustOnNextPlay` as a side effect, as in C#).
fn result_pile_type_for_card_play(g: &mut Game, card: CardUid) -> PileType {
    if g.card(card).is_dupe || g.card(card).ty() == CardType::Power {
        return PileType::None;
    }
    let base = if g.card(card).exhaust_on_next_play || has_keyword(g, card, Keywords::EXHAUST) {
        g.card_mut(card).exhaust_on_next_play = false;
        PileType::Exhaust
    } else {
        PileType::Discard
    };
    card_b(g.card(card).id).result_pile_type_for_card_play(g, card, base)
}

/// `CardModel.OnPlayWrapper(ctx, target, isAutoPlay, resources)`
pub fn on_play_wrapper(cx: &mut Cx, card: CardUid, target: Option<CreatureId>, is_auto_play: bool, resources: ResourceInfo) -> R {
    {
        let c = cx.card_mut(card);
        c.current_target = target;
        c.current_play_index = 0;
    }
    if !is_auto_play {
        card_pile::add_during_manual_card_play(cx, card)?;
    } else {
        card_pile::add_to(cx, card, PileType::Play)?;
    }
    if !(cx.card(card).pile.is_combat_pile() && cx.in_combat()) {
        return Ok(());
    }
    let default_pile = result_pile_type_for_card_play(cx.g, card);
    let (result_pile, result_position, mods) =
        hook::modify_card_play_result_pile_type_and_position(cx.g, card, is_auto_play, &resources, default_pile, CardPilePosition::Bottom);
    for m in mods {
        crate::dispatch::call_attributed!(cx, m, after_modifying_card_play_result_pile_or_position(card, result_pile, result_position))?;
    }
    // GeneratePlayCount
    let (play_count, mods) = hook::modify_card_play_count(cx.g, card, enchanted_replay_count(cx.g, card) + 1, target);
    hook::after_modifying_card_play_count(cx, card, &mods)?;
    if cx.is_dead(cx.card(card).owner.creature()) {
        return Ok(());
    }
    let id = cx.card(card).id;
    cx.log(LogEvent::CardPlayed { card, id, target });
    combat::begin_card_or_potion_effect(cx.g);
    let entered = cx.cause_enter(ModelRef::Card(card));
    let r = play_loop(cx, card, target, is_auto_play, resources, result_pile, play_count);
    cx.cause_leave(entered);
    // `finally`: on a suspension the whole root is replayed from its snapshot, so the depth
    // counter is restored with it; on normal exit (including early return) it is decremented.
    if !matches!(r, Err(crate::exec::Interrupt::Suspend)) {
        combat::end_card_or_potion_effect(cx.g);
    }
    if !r? {
        return Ok(());
    }
    if cx.card(card).pile == PileType::Play {
        match result_pile {
            PileType::None => card_pile::remove_from_combat(cx, &[card])?,
            PileType::Exhaust => card_cmd::exhaust(cx, card, false)?,
            p => {
                card_pile::add(cx, card, p, result_position, None)?;
            }
        }
    }
    let owner = cx.card(card).owner;
    combat::check_for_empty_hand(cx, owner)?;
    let c = cx.card_mut(card);
    c.cost.after_card_played_cleanup();
    c.temp_star_costs.retain(|t| !t.clears_when_played);
    c.current_target = None;
    c.current_play_index = 0;
    Ok(())
}

/// The per-play loop of `OnPlayWrapper`. Returns `false` if the wrapper must return early
/// (the owner died mid-play).
fn play_loop(cx: &mut Cx, card: CardUid, target: Option<CreatureId>, is_auto_play: bool, resources: ResourceInfo, result_pile: PileType, play_count: i32) -> R<bool> {
    let id = cx.card(card).id;
    let oc = cx.card(card).owner.creature();
    for i in 0..play_count {
        cx.card_mut(card).current_play_index = i;
        let serial = cx.combat().next_play_serial;
        cx.combat_mut().next_play_serial += 1;
        let play = CardPlay { card, target, result_pile, resources, is_auto_play, play_index: i, play_count, serial };
        hook::before_card_played(cx, &play)?;
        cx.history_add(Some(oc), HistoryKind::CardPlayStarted { play });
        crate::coverage::hit(crate::coverage::Kind::Card, id as usize);
        card_b(id).on_play(cx, card, &play)?;
        if cx.is_dead(oc) {
            return Ok(false);
        }
        if let Some(e) = cx.card(card).enchant.as_ref().map(|e| e.id) {
            enchantment_b(e).on_play(cx, card, &play)?;
            if cx.is_dead(oc) {
                return Ok(false);
            }
        }
        if let Some(a) = cx.card(card).afflict.as_ref().map(|a| a.id) {
            affliction_b(a).on_play(cx, card, target)?;
            if cx.is_dead(oc) {
                return Ok(false);
            }
        }
        let was_ethereal = has_keyword(cx.g, card, Keywords::ETHEREAL);
        cx.history_add(Some(oc), HistoryKind::CardPlayFinished { play, was_ethereal });
        if hook::in_progress(cx.g) {
            hook::after_card_played(cx, &play)?;
            if cx.is_dead(oc) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// `CardModel.MoveToResultPileWithoutPlaying(ctx)`
pub fn move_to_result_pile_without_playing(cx: &mut Cx, card: CardUid) -> R {
    if cx.card(card).pile == PileType::Play {
        if cx.card(card).is_dupe {
            card_pile::remove_from_combat(cx, &[card])?;
        } else if cx.card(card).exhaust_on_next_play || has_keyword(cx.g, card, Keywords::EXHAUST) {
            card_cmd::exhaust(cx, card, false)?;
        } else {
            card_pile::add_to(cx, card, PileType::Discard)?;
        }
    }
    Ok(())
}

/// `CardModel.OnTurnEndInHandWrapper(ctx)`
pub fn on_turn_end_in_hand_wrapper(cx: &mut Cx, card: CardUid) -> R {
    card_pile::add_to(cx, card, PileType::Play)?;
    let id = cx.card(card).id;
    card_b(id).on_turn_end_in_hand(cx, card)?;
    if has_keyword(cx.g, card, Keywords::ETHEREAL) {
        card_cmd::exhaust(cx, card, true)?;
    } else {
        card_pile::add_to(cx, card, PileType::Discard)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ upgrade / clone

/// `UpgradeInternal()` + `FinalizeUpgradeInternal()`: table-driven `OnUpgrade`.
pub fn upgrade_internal(g: &mut Game, card: CardUid) {
    let def = g.card(card).def();
    {
        let c = g.card_mut(card);
        assert!(c.upgrade < def.max_upgrade, "{:?} cannot be upgraded past its MaxUpgradeLevel.", c.id);
        c.upgrade += 1;
        for (key, delta) in def.up_vars {
            c.add_var(*key, *delta);
        }
        if def.up_cost != 0 {
            c.cost.upgrade_by(def.up_cost as i32);
        }
        c.keywords |= def.up_kw_add;
        c.keywords -= def.up_kw_remove;
    }
    card_b(def.id).on_upgrade(g, card);
}

/// `DowngradeInternal()`
pub fn downgrade_internal(g: &mut Game, card: CardUid) {
    let def = g.card(card).def();
    {
        let c = g.card_mut(card);
        c.upgrade = 0;
        c.vars = def.vars.iter().map(|v| v.base).collect();
        c.cost.base = c.cost.canonical;
        c.base_star_cost = def.star_cost as i32;
        c.keywords = def.keywords;
    }
    card_b(def.id).after_downgraded(g, card);
    if let Some(e) = g.card(card).enchant.as_ref().map(|e| e.id) {
        let b = enchantment_b(e);
        b.on_enchant(g, card);
        b.recalculate_values(g, card);
    }
    if let Some(a) = g.card(card).afflict.as_ref().map(|a| a.id) {
        affliction_b(a).after_applied(g, card);
    }
}

/// `CardModel.CreateClone()` (combat only).
pub fn create_clone(g: &mut Game, card: CardUid) -> CardUid {
    let p = g.card(card).pile;
    assert!(p == PileType::None || p.is_combat_pile(), "Cannot create a clone of a card that is not in a combat pile.");
    let new = combat::clone_card(g, card);
    let c = g.card_mut(new);
    c.clone_of = Some(card);
    c.exhaust_on_next_play = false;
    new
}

/// `CardModel.CreateDupe()`
pub fn create_dupe(g: &mut Game, card: CardUid) -> CardUid {
    if g.card(card).is_dupe {
        let of = g.card(card).clone_of.expect("dupe has a source");
        return create_dupe(g, of);
    }
    let new = create_clone(g, card);
    let c = g.card_mut(new);
    c.is_dupe = true;
    c.remove_keyword(Keywords::EXHAUST);
    new
}

/// The other living players of `p`'s combat (`AnyAlly` targets: `CombatState.PlayerCreatures`
/// minus the owner, alive).
pub fn living_teammates(g: &Game, p: PlayerId) -> Vec<CreatureId> {
    g.player_ids().filter(|&q| q != p && g.is_alive(q.creature()) && g.creature(q.creature()).in_combat).map(PlayerId::creature).collect()
}
