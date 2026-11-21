//! Hook traits (`AbstractModel`'s virtual hook surface), implements-masks and listener iteration.
//!
//! One generic trait, [`Hooks<Me>`], carries every hook with a no-op default; `Me` is the
//! handle type of the implementing model kind (`PowerRef`, `RelicRef`, `CardUid`, ...).
//! Notification hooks take `&mut Cx` and return [`R`]; `modify_*`/`should_*` hooks are
//! pure queries over `&Game`.
//!
//! Dispatchers (the `Hook.*` static methods) live in [`crate::dispatch`].

use smallvec::SmallVec;

use crate::cmd::attack::AttackCommand;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::registry::reg;
use crate::run::shop::ShopEntryInfo;
use crate::run::types::{CardCreationOptions, CardReward, CardRewardAlt, Reward};
use crate::run::rest::RestOption;
use crate::state::*;
use crate::types::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutoPlayType {
    None,
    Default,
    SlyDiscard,
}

/// What a hook needs to know about a room (`AbstractRoom` / `CombatRoom`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RoomInfo {
    pub room_type: RoomType,
    pub encounter: Option<EncounterId>,
    pub is_combat: bool,
}

/// Bitset of implemented hooks.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct HookMask(pub [u64; 4]);
impl HookMask {
    pub const EMPTY: HookMask = HookMask([0; 4]);
    pub const fn of(ids: &[HookId]) -> HookMask {
        let mut m = [0u64; 4];
        let mut i = 0;
        while i < ids.len() {
            let b = ids[i] as usize;
            m[b / 64] |= 1 << (b % 64);
            i += 1;
        }
        HookMask(m)
    }
    #[inline]
    pub fn has(&self, id: HookId) -> bool {
        let b = id as usize;
        self.0[b / 64] & (1 << (b % 64)) != 0
    }
    pub const fn union(self, o: HookMask) -> HookMask {
        HookMask([self.0[0] | o.0[0], self.0[1] | o.0[1], self.0[2] | o.0[2], self.0[3] | o.0[3]])
    }
}

macro_rules! define_hooks {
    (
        notify { $( $(#[$nm:meta])* $name:ident ( $($arg:ident : $ty:ty),* $(,)? ); )* }
        query { $( $(#[$qm:meta])* $qname:ident ( $($qarg:ident : $qty:ty),* $(,)? ) -> $ret:ty = $default:expr; )* }
    ) => {
        #[allow(non_camel_case_types)]
        #[repr(u16)]
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum HookId { $($name,)* $($qname,)* }

        #[allow(unused_variables)]
        pub trait Hooks<Me: Copy>: Sync + 'static {
            /// Which hooks this model overrides (emitted by the `hooks!` macro).
            fn mask(&self) -> HookMask { HookMask::EMPTY }
            $( $(#[$nm])* fn $name(&self, cx: &mut Cx, me: Me, $($arg: $ty),*) -> R { Ok(()) } )*
            $( $(#[$qm])* fn $qname(&self, g: &Game, me: Me, $($qarg: $qty),*) -> $ret { $default } )*
        }
    };
}

define_hooks! {
    notify {
        after_act_entered();
        before_attack(command: &AttackCommand);
        /// `command` is the attack itself: a listener may prune its results (`SuckPower`), which later
        /// listeners and the caller of `Execute` then see.
        after_attack(command: &mut AttackCommand);
        after_auto_post_play_phase_entered(player: PlayerId);
        after_auto_pre_play_phase_entered_early(player: PlayerId);
        after_auto_pre_play_phase_entered(player: PlayerId);
        after_auto_pre_play_phase_entered_late(player: PlayerId);
        after_block_cleared(creature: CreatureId);
        before_block_gained(creature: CreatureId, amount: Dec, props: ValueProp, card_source: Option<CardUid>);
        after_block_gained(creature: CreatureId, amount: Dec, props: ValueProp, card_source: Option<CardUid>);
        after_block_broken(creature: CreatureId);
        after_card_changed_piles(card: CardUid, old_pile: PileType, cloned_by: Option<ModelRef>);
        after_card_changed_piles_late(card: CardUid, old_pile: PileType, cloned_by: Option<ModelRef>);
        after_card_discarded(card: CardUid);
        after_card_drawn_early(card: CardUid, from_hand_draw: bool);
        after_card_drawn(card: CardUid, from_hand_draw: bool);
        after_card_entered_combat(card: CardUid);
        /// `creator`: the player who generated the card (`null` for a card no player made).
        after_card_generated_for_combat(card: CardUid, creator: Option<PlayerId>);
        after_card_exhausted(card: CardUid, caused_by_ethereal: bool);
        before_card_auto_played(card: CardUid, target: Option<CreatureId>, ty: AutoPlayType);
        before_card_played(play: &CardPlay);
        after_card_played(play: &CardPlay);
        after_card_played_late(play: &CardPlay);
        before_combat_start();
        before_combat_start_late();
        after_combat_end(room: &RoomInfo);
        after_combat_victory_early(room: &RoomInfo);
        after_combat_victory(room: &RoomInfo);
        after_creature_added_to_combat(creature: CreatureId);
        after_current_hp_changed(creature: CreatureId, delta: Dec);
        after_damage_given(dealer: Option<CreatureId>, result: &DamageResult, props: ValueProp, target: CreatureId, card_source: Option<CardUid>);
        before_damage_received(target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>);
        after_damage_received(target: CreatureId, result: &DamageResult, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>);
        after_damage_received_late(target: CreatureId, result: &DamageResult, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>);
        before_death(creature: CreatureId);
        after_death(creature: CreatureId, was_removal_prevented: bool);
        after_died_to_doom(creatures: &[CreatureId]);
        after_energy_reset(player: PlayerId);
        after_energy_reset_late(player: PlayerId);
        after_energy_spent(card: CardUid, amount: i32);
        before_card_removed(card: CardUid);
        before_flush(player: PlayerId);
        before_flush_late(player: PlayerId);
        after_flush(player: PlayerId, flushed: &[CardUid], retained: &[CardUid]);
        after_gold_gained(player: PlayerId);
        before_hand_draw(player: PlayerId);
        before_hand_draw_late(player: PlayerId);
        after_hand_emptied(player: PlayerId);
        after_modifying_block_amount(modified_amount: Dec, card_source: Option<CardUid>, play: Option<&CardPlay>);
        after_modifying_card_play_count(card: CardUid);
        after_modifying_card_play_result_pile_or_position(card: CardUid, pile: PileType, position: CardPilePosition);
        after_modifying_orb_passive_trigger_count(orb: OrbRef);
        after_modifying_card_reward_options();
        after_modifying_damage_amount(card_source: Option<CardUid>);
        after_modifying_energy_gain();
        after_modifying_gold_gained(player: PlayerId, amount: Dec);
        after_modifying_hand_draw();
        after_preventing_draw();
        after_modifying_hp_lost_before_osty();
        after_modifying_hp_lost_after_osty();
        after_modifying_power_amount_received(power: PowerRef);
        after_modifying_power_amount_given(power: PowerRef);
        after_modifying_rewards();
        after_orb_channeled(player: PlayerId, orb: OrbRef);
        after_orb_evoked(orb: &OrbInst, targets: &[CreatureId]);
        after_osty_revived(osty: CreatureId);
        before_potion_used(potion: PotionRef, potion_id: PotionId, target: Option<CreatureId>);
        after_potion_used(potion: PotionRef, potion_id: PotionId, target: Option<CreatureId>);
        after_potion_discarded(potion: PotionRef, potion_id: PotionId);
        after_potion_procured(potion: PotionRef);
        before_power_amount_changed(power: PowerRef, amount: Dec, target: CreatureId, applier: Option<CreatureId>, card_source: Option<CardUid>);
        after_power_amount_changed(power: PowerRef, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>);
        after_preventing_block_clear(creature: CreatureId);
        after_preventing_death(creature: CreatureId);
        after_rest_site_heal(player: PlayerId, is_mimicked: bool);
        after_rest_site_smith(player: PlayerId);
        before_room_entered(room: &RoomInfo);
        after_room_entered(room: &RoomInfo);
        after_shuffle(player: PlayerId);
        after_stars_spent(player: PlayerId, amount: i32);
        after_stars_gained(player: PlayerId, amount: i32);
        after_forge(player: PlayerId, amount: Dec, source: Option<ModelRef>);
        after_summon(amount: Dec);
        after_taking_extra_turn(player: PlayerId);
        before_side_turn_start(side: CombatSide, participants: &[CreatureId]);
        after_side_turn_start(side: CombatSide, participants: &[CreatureId]);
        after_side_turn_start_late(side: CombatSide, participants: &[CreatureId]);
        after_player_turn_start_early(player: PlayerId);
        after_player_turn_start(player: PlayerId);
        after_player_turn_start_late(player: PlayerId);
        before_side_turn_end_very_early(side: CombatSide, participants: &[CreatureId]);
        before_side_turn_end_early(side: CombatSide, participants: &[CreatureId]);
        before_side_turn_end(side: CombatSide, participants: &[CreatureId]);
        after_side_turn_end(side: CombatSide, participants: &[CreatureId]);
        after_side_turn_end_late(side: CombatSide, participants: &[CreatureId]);
        /// `ModifyShuffleOrder` mutates the draw pile order in place (it is `void` in C#).
        modify_shuffle_order(player: PlayerId, is_initial_shuffle: bool);
        // ---- run-level hooks whose C# forms mutate lists or return models; `modified` reports the C# bool result.
        after_reward_taken(reward: &Reward);
        after_add_to_deck_prevented(card: CardUid);
        try_modify_rewards(player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool);
        try_modify_rewards_late(player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool);
        modify_card_reward_creation_options(player: PlayerId, options: &mut CardCreationOptions);
        modify_card_reward_creation_options_late(player: PlayerId, options: &mut CardCreationOptions);
        try_modify_card_reward_options(player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions, modified: &mut bool);
        try_modify_card_reward_options_late(player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions, modified: &mut bool);
        try_modify_card_reward_alternatives(player: PlayerId, reward: &CardReward, alternatives: &mut Vec<CardRewardAlt>, modified: &mut bool);
        /// Set `replacement` to substitute the card entering the deck (the new card must be a fresh run card).
        try_modify_card_being_added_to_deck(card: CardUid, replacement: &mut Option<CardUid>);
        try_modify_card_being_added_to_deck_late(card: CardUid, replacement: &mut Option<CardUid>);
        modify_merchant_card_pool(player: PlayerId, options: &mut Vec<CardId>);
        modify_merchant_card_creation_results(player: PlayerId, cards: &mut Vec<CardUid>);
        after_item_purchased(player: PlayerId, entry: &ShopEntryInfo, gold_spent: i32);
        try_modify_rest_site_options(player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool);
        try_modify_rest_site_heal_rewards(player: PlayerId, rewards: &mut Vec<Reward>, is_mimicked: bool, modified: &mut bool);
        modify_generated_map(act_index: i32);
        modify_generated_map_late(act_index: i32);
        after_map_generated(act_index: i32);
    }
    query {
        modify_attack_hit_count(attack: &AttackCommand, hit_count: i32) -> i32 = hit_count;
        modify_block_additive(target: CreatureId, block: Dec, props: ValueProp, card_source: Option<CardUid>, play: Option<&CardPlay>) -> Dec = Dec::ZERO;
        modify_block_multiplicative(target: CreatureId, block: Dec, props: ValueProp, card_source: Option<CardUid>, play: Option<&CardPlay>) -> Dec = Dec::ONE;
        modify_card_play_count(card: CardUid, target: Option<CreatureId>, play_count: i32) -> i32 = play_count;
        modify_card_play_result_pile_type_and_position(card: CardUid, is_auto_play: bool, resources: &ResourceInfo, pile: PileType, position: CardPilePosition) -> (PileType, CardPilePosition) = (pile, position);
        modify_orb_passive_trigger_counts(orb: OrbRef, trigger_count: i32) -> i32 = trigger_count;
        modify_damage_additive(target: Option<CreatureId>, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = Dec::ZERO;
        /// Returns `None` for "no cap" (`decimal.MaxValue`).
        modify_damage_cap(target: Option<CreatureId>, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Option<Dec> = None;
        modify_damage_multiplicative(target: Option<CreatureId>, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = Dec::ONE;
        modify_energy_gain(player: PlayerId, amount: Dec) -> Dec = amount;
        modify_gold_gained(player: PlayerId, amount: Dec) -> Dec = amount;
        modify_hand_draw(player: PlayerId, count: Dec) -> Dec = count;
        modify_hand_draw_late(player: PlayerId, count: Dec) -> Dec = count;
        modify_hp_lost_before_osty(target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = amount;
        modify_hp_lost_before_osty_late(target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = amount;
        modify_hp_lost_after_osty(target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = amount;
        modify_hp_lost_after_osty_late(target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = amount;
        modify_max_energy(player: PlayerId, amount: Dec) -> Dec = amount;
        modify_orb_value(orb: &OrbInst, value: Dec) -> Dec = value;
        modify_power_amount_given_additive(power: PowerId, giver: CreatureId, amount: Dec, target: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = Dec::ZERO;
        modify_power_amount_given_multiplicative(power: PowerId, giver: CreatureId, amount: Dec, target: Option<CreatureId>, card_source: Option<CardUid>) -> Dec = Dec::ONE;
        modify_rest_site_heal_amount(creature: CreatureId, amount: Dec) -> Dec = amount;
        modify_summon_amount(amount: Dec, source: Option<ModelRef>) -> Dec = amount;
        modify_unblocked_damage_target(target: CreatureId, amount: Dec, props: ValueProp, dealer: Option<CreatureId>) -> CreatureId = target;
        modify_odds_increase_for_unrolled_room_type(room_type: RoomType, odds_increase: f32) -> f32 = odds_increase;
        modify_x_value(card: CardUid, original_value: i32) -> i32 = original_value;
        /// `TryModifyEnergyCostInCombat`: `Some(new_cost)` when modified.
        try_modify_energy_cost_in_combat(card: CardUid, original_cost: Dec) -> Option<Dec> = None;
        try_modify_energy_cost_in_combat_late(card: CardUid, original_cost: Dec) -> Option<Dec> = None;
        /// `TryModifyKeywordsInCombat`: returns the (possibly changed) keyword set.
        try_modify_keywords_in_combat(card: CardUid, keywords: Keywords) -> Keywords = keywords;
        try_modify_star_cost(card: CardUid, original_cost: Dec) -> Option<Dec> = None;
        try_modify_power_amount_received(power: PowerId, target: CreatureId, amount: Dec, applier: Option<CreatureId>) -> Option<Dec> = None;
        should_add_to_deck(card: CardUid) -> bool = true;
        should_afflict(card: CardUid, affliction: AfflictionId) -> bool = true;
        should_allow_hitting(creature: CreatureId) -> bool = true;
        should_allow_targeting(target: CreatureId) -> bool = true;
        should_clear_block(creature: CreatureId) -> bool = true;
        should_die(creature: CreatureId) -> bool = true;
        should_die_late(creature: CreatureId) -> bool = true;
        should_disable_remaining_rest_site_options(player: PlayerId) -> bool = true;
        should_draw(player: PlayerId, from_hand_draw: bool) -> bool = true;
        should_ethereal_trigger(card: CardUid) -> bool = true;
        should_flush(player: PlayerId) -> bool = true;
        should_gain_stars(amount: Dec) -> bool = true;
        should_generate_treasure(player: PlayerId) -> bool = true;
        should_pay_excess_energy_cost_with_stars() -> bool = false;
        should_play(card: CardUid, auto_play_type: AutoPlayType) -> bool = true;
        should_player_reset_energy(player: PlayerId) -> bool = true;
        should_proceed_to_next_map_point() -> bool = true;
        should_procure_potion(player: PlayerId, potion: PotionId) -> bool = true;
        should_power_be_removed_on_death(power: PowerRef) -> bool = true;
        should_allow_merchant_card_removal() -> bool = true;
        should_creature_be_removed_from_combat_after_death(creature: CreatureId) -> bool = true;
        should_stop_combat_from_ending() -> bool = false;
        should_take_extra_turn(player: PlayerId) -> bool = false;
        should_force_potion_reward(player: PlayerId, room_type: RoomType) -> bool = false;
        should_allow_free_travel() -> bool = false;
        modify_card_reward_upgrade_odds(card: CardUid, odds: Dec) -> Dec = odds;
        should_allow_selecting_more_card_rewards() -> bool = false;
        modify_merchant_card_rarity(rarity: CardRarity) -> CardRarity = rarity;
        modify_merchant_price(player: PlayerId, entry: &ShopEntryInfo, cost: Dec) -> Dec = cost;
        should_refill_merchant_entry(player: PlayerId, entry: &ShopEntryInfo) -> bool = false;
        modify_next_event(event: EventId) -> EventId = event;
        /// `ModifyUnknownMapPointRoomTypes`: `types` is the allowed set in ascending `RoomType` order.
        modify_unknown_map_point_room_types(types: Vec<RoomType>) -> Vec<RoomType> = types;
        should_allow_ancient(ancient: EventId) -> bool = true;
    }
}

/// Implements [`Hooks`] and derives the implements-mask from the methods written.
///
/// ```ignore
/// hooks! { impl Hooks<PowerRef> for StrengthPower {
///     fn modify_damage_additive(&self, g: &Game, me: PowerRef, ...) -> Dec { ... }
/// }}
/// ```
#[macro_export]
macro_rules! hooks {
    (impl Hooks<$me:ty> for $t:ty { $( $(#[$m:meta])* fn $name:ident $args:tt $(-> $ret:ty)? $body:block )* }) => {
        impl $crate::hooks::Hooks<$me> for $t {
            fn mask(&self) -> $crate::hooks::HookMask {
                const M: $crate::hooks::HookMask = $crate::hooks::HookMask::of(&[$($crate::hooks::HookId::$name),*]);
                M
            }
            $( $(#[$m])* fn $name $args $(-> $ret)? $body )*
        }
    };
}

// ------------------------------------------------------------------ listener iteration

pub type Listeners = SmallVec<[ModelRef; 8]>;

#[inline]
fn push_card(g: &Game, c: CardUid, hook: HookId, out: &mut Listeners, with_affliction: bool) {
    let r = reg();
    let card = g.card(c);
    if r.card_masks[card.id as usize].has(hook) {
        out.push(ModelRef::Card(c));
    }
    if with_affliction {
        if let Some(a) = &card.afflict {
            if r.affliction_masks[a.id as usize].has(hook) {
                out.push(ModelRef::Affliction(c));
            }
        }
    }
    if let Some(e) = &card.enchant {
        if r.enchantment_masks[e.id as usize].has(hook) {
            out.push(ModelRef::Enchantment(c));
        }
    }
}

/// `CombatState.IterateHookListeners()`: the eager snapshot, filtered to models that implement `hook`.
pub fn combat_listeners(g: &Game, hook: HookId, out: &mut Listeners) {
    let Some(c) = g.combat.as_deref() else { return };
    let r = reg();
    for &cid in c.allies.iter().chain(c.enemies.iter()) {
        let cr = g.creature(cid);
        for &pu in &cr.powers {
            let p = &c.powers[pu.idx()];
            if r.power_masks[p.id as usize].has(hook) {
                out.push(ModelRef::Power(PowerRef { owner: cid, uid: pu }));
            }
        }
        if !cr.is_player {
            if let Some(m) = &cr.monster {
                if r.monster_masks[m.id as usize].has(hook) {
                    out.push(ModelRef::Monster(cid));
                }
            }
        } else {
            // Player.IterateHookListeners: the player's relics, potions, orbs and cards.
            let pid = cr.player.expect("a player creature has a player");
            let player = g.player(pid);
            let pc = &c.pcs[pid.idx()];
            if !player.active_for_hooks {
                continue;
            }
            for rel in &player.relics {
                if !rel.is_melted && r.relic_masks[rel.id as usize].has(hook) {
                    out.push(ModelRef::Relic(rel.uid));
                }
            }
            for p in player.potions.iter().flatten() {
                if r.potion_masks[p.id as usize].has(hook) {
                    out.push(ModelRef::Potion(p.uid));
                }
            }
            for o in &pc.orbs {
                if r.orb_masks[o.id as usize].has(hook) {
                    out.push(ModelRef::Orb(o.uid));
                }
            }
            // Most hooks have no card listeners at all: skip the walk over every pile.
            if g.card_hooks.has(hook) {
                for pile in ALL_PILES {
                    for &card in pc.pile(pile) {
                        push_card(g, card, hook, out, true);
                    }
                }
            } else {
                #[cfg(debug_assertions)]
                {
                    let n = out.len();
                    for pile in ALL_PILES {
                        for &card in pc.pile(pile) {
                            push_card(g, card, hook, out, true);
                        }
                    }
                    assert!(out.len() == n, "card hook mask missed a listener of {hook:?}: {:?}", &out[n..]);
                }
            }
        }
    }
}

/// First stage of `RunState.IterateHookListeners`: per player in slot order, deck cards with their
/// enchantments, then (only when not delegating to a combat) relics and potions.
// MP-APPROX: the order across players is taken as player-major.
pub fn run_listeners(g: &Game, hook: HookId, with_relics_and_potions: bool, out: &mut Listeners) {
    let r = reg();
    for player in &g.players {
        if !player.active_for_hooks {
            continue;
        }
        if g.card_hooks.has(hook) {
            for &card in &player.deck {
                push_card(g, card, hook, out, false);
            }
        } else {
            #[cfg(debug_assertions)]
            {
                let n = out.len();
                for &card in &player.deck {
                    push_card(g, card, hook, out, false);
                }
                assert!(out.len() == n, "card hook mask missed a deck listener of {hook:?}: {:?}", &out[n..]);
            }
        }
        if with_relics_and_potions {
            for rel in &player.relics {
                if !rel.is_melted && r.relic_masks[rel.id as usize].has(hook) {
                    out.push(ModelRef::Relic(rel.uid));
                }
            }
            for p in player.potions.iter().flatten() {
                if r.potion_masks[p.id as usize].has(hook) {
                    out.push(ModelRef::Potion(p.uid));
                }
            }
        }
    }
}

/// `CombatState.Contains` / `RunState.Contains`: the lazy check made just before each listener is invoked.
#[inline]
pub fn still_listening(g: &Game, m: ModelRef) -> bool {
    still_listening_at(g, m, u32::MAX)
}

/// `still_listening` for a listener taken from a snapshot made when the slot-reuse log
/// (`Game::reused_cards`) had `epoch` entries. The C# snapshot holds objects, so a card removed
/// during the dispatch is skipped even if its arena slot has been given to a new card since.
#[inline]
pub fn still_listening_at(g: &Game, m: ModelRef, epoch: u32) -> bool {
    let card_ok = |c: CardUid| !g.card(c).removed && !g.reused_cards.reused_since(c, epoch);
    let active = |p: PlayerId| g.player(p).active_for_hooks;
    match m {
        ModelRef::Power(p) => g.creature(p.owner).in_combat && g.creature(p.owner).player.is_none_or(active),
        ModelRef::Monster(c) => g.creature(c).in_combat,
        ModelRef::Relic(r) => g.players.iter().find(|pl| pl.relics.iter().any(|x| x.uid == r)).is_some_and(|pl| pl.active_for_hooks),
        ModelRef::Potion(p) => g.potion_inst(p).is_some() && active(p.owner()),
        ModelRef::Orb(o) => g.orb_inst(o).is_some() && active(o.owner()),
        ModelRef::Card(c) => card_ok(c) && active(g.card(c).owner),
        ModelRef::Affliction(c) => g.card(c).afflict.is_some() && card_ok(c) && active(g.card(c).owner),
        ModelRef::Enchantment(c) => g.card(c).enchant.is_some() && card_ok(c) && active(g.card(c).owner),
    }
}
