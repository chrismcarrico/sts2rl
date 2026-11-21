//! Behaviour traits per model kind and the global registry that maps IDs to behaviour.
//!
//! Content crates implement these traits on zero-sized types and register them; the
//! engine reaches content only through [`reg()`], never by name.

use std::sync::OnceLock;

use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::hooks::{HookMask, Hooks};
use crate::monster::MoveGraph;
use crate::state::*;
use crate::types::*;

#[allow(unused_variables)]
pub trait CardBehavior: Hooks<CardUid> {
    /// False for scaffolded classes that have not been ported yet.
    fn ported(&self) -> bool {
        true
    }
    /// `OnPlay`
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        Ok(())
    }
    /// `AddExtraArgsToDescription`: description variables beyond the card's numeric dynamic vars,
    /// read from the instance. Display only.
    fn text_vars(&self, g: &Game, me: CardUid) -> Vec<(&'static str, crate::view::TextVar)> {
        Vec::new()
    }
    /// `OnTurnEndInHand` (only called when the card table says `turn_end_in_hand`).
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        Ok(())
    }
    /// `IsPlayable` (card-logic gate).
    fn is_playable(&self, g: &Game, me: CardUid) -> bool {
        true
    }
    /// `TargetType` when the class overrides it dynamically.
    fn target_type(&self, g: &Game, me: CardUid) -> TargetType {
        g.card(me).def().target
    }
    /// `CalculatedVar` multiplier lambda: `value = CalculationBase + CalculationExtra * multiplier`.
    /// `key` is the calculated var being resolved (`CalculatedDamage`, `CalculatedBlock`, ...).
    fn calc_multiplier(&self, g: &Game, me: CardUid, key: Var, target: Option<CreatureId>) -> Dec {
        Dec::ZERO
    }
    /// `AfterCreated`
    fn after_created(&self, g: &mut Game, me: CardUid) {}
    /// `AfterDowngraded`
    fn after_downgraded(&self, g: &mut Game, me: CardUid) {}
    /// A quest card's `OnQuestComplete()` (Spoils Map at its marked treasure room); returns the gold given.
    fn on_quest_complete(&self, cx: &mut Cx, me: CardUid) -> R<i32> {
        Ok(0)
    }
    /// Override of `CardModel.Type` for a card whose type depends on its own state.
    fn card_type(&self, card: &CardInst) -> CardType {
        card.def().ty
    }
    /// Override of `GetResultPileTypeForCardPlay()`; `base` is what `CardModel` would return
    /// (never called for dupes and Power cards, which the base sends nowhere).
    fn result_pile_type_for_card_play(&self, g: &Game, me: CardUid, base: PileType) -> PileType {
        base
    }
    /// `AfterTransformedTo`
    fn after_transformed_to(&self, g: &mut Game, me: CardUid) {}
    /// `GainsBlock` when dynamic.
    fn gains_block(&self, g: &Game, me: CardUid) -> bool {
        g.card(me).def().gains_block
    }
    /// `HasTurnEndInHandEffect`
    fn has_turn_end_in_hand_effect(&self, g: &Game, me: CardUid) -> bool {
        g.card(me).def().turn_end_in_hand
    }
    /// Extra behaviour run by `OnUpgrade` beyond the table-driven deltas (rare).
    fn on_upgrade(&self, g: &mut Game, me: CardUid) {}
    /// `KnowledgeDemon.IChoosable.OnChosen()`: the player picked this card from the demon's offer.
    fn on_chosen(&self, cx: &mut Cx, me: CardUid) -> R {
        Ok(())
    }
    /// Sovereign Blade: `AddDamage(amount)` + `AfterForged()` (called by `ForgeCmd`).
    fn on_forged(&self, g: &mut Game, me: CardUid, amount: Dec) {}
    /// Sovereign Blade: `CreatedThroughForge = true`.
    fn on_created_through_forge(&self, g: &mut Game, me: CardUid) {}
}

#[allow(unused_variables)]
pub trait PowerBehavior: Hooks<PowerRef> {
    fn ported(&self) -> bool {
        true
    }
    /// `BeforeApplied`: runs before the power is attached to `target` (the instance already exists).
    fn before_applied(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
        Ok(())
    }
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
        Ok(())
    }
    fn after_removed(&self, cx: &mut Cx, me: PowerRef, old_owner: CreatureId) -> R {
        Ok(())
    }
    fn should_power_be_removed_after_owner_death(&self, g: &Game, me: PowerRef) -> bool {
        true
    }
    fn should_owner_death_trigger_fatal(&self, g: &Game, me: PowerRef) -> bool {
        true
    }
    /// `Type` when computed (the `Temporary*` families).
    fn power_type(&self, g: &Game, me: PowerRef) -> PowerType {
        g.power(me).id.def().ty
    }
    /// `DisplayAmount`
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        g.power(me).amount
    }
    /// `ShouldScaleInMultiplayer`
    fn should_scale_in_multiplayer(&self) -> bool {
        false
    }
    /// `GetScaledAmountForMultiplayer(combatState, applier, amount, target, cardSource)`, consulted
    /// with more than one player in the fight.
    // MP-APPROX: the base `PowerModel` body is not preserved; taken as `amount * players` for a
    // power that scales and `amount` otherwise.
    fn scaled_amount_for_multiplayer(&self, g: &Game, applier: Option<CreatureId>, amount: Dec, target: CreatureId, card_source: Option<CardUid>) -> Dec {
        if self.should_scale_in_multiplayer() {
            amount * Dec::from_i32(g.players.len() as i32)
        } else {
            amount
        }
    }
}

#[allow(unused_variables)]
pub trait RelicBehavior: Hooks<RelicRef> {
    fn ported(&self) -> bool {
        true
    }
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        Ok(())
    }
    fn after_removed(&self, cx: &mut Cx, me: RelicRef) -> R {
        Ok(())
    }
    /// `IsAllowed(runState)`
    fn is_allowed(&self, g: &Game) -> bool {
        true
    }
    /// `IsAllowedAtNeow(player) => IsAllowed(player.RunState)` unless overridden.
    fn is_allowed_at_neow(&self, g: &Game) -> bool {
        self.is_allowed(g)
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        false
    }
    /// `DisplayAmount` (counter shown on the relic), if `ShowCounter`.
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        None
    }
    /// The description's `StringVar`s and the dynamic vars the class rewrites per instance
    /// (`DynamicVars["X"].BaseValue = ..`), for `inst` or, when `None`, for a relic of this class
    /// the player does not hold (an offer): values that depend on the instance are then
    /// `TextVar::Empty` or the canonical number. Display only.
    fn text_vars(&self, g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, crate::view::TextVar)> {
        Vec::new()
    }
    /// The player chose a rest-site option this relic provides (Girya's LIFT, Pumpkin Candle's KINDLE).
    fn on_rest_site_option(&self, cx: &mut Cx, me: RelicRef, option: crate::run::rest::RestOption) -> R {
        Ok(())
    }
    /// The player chose the card-reward alternative this relic added.
    fn on_card_reward_alternative(&self, cx: &mut Cx, reward: &mut crate::run::types::CardReward) -> R {
        Ok(())
    }
}

/// `EventModel` / `AncientEventModel`. See `run::event` for the helpers an event uses.
#[allow(unused_variables)]
pub trait EventBehavior: Sync + 'static {
    fn ported(&self) -> bool {
        true
    }
    /// `IsAllowed(runState)`
    fn is_allowed(&self, g: &Game) -> bool {
        true
    }
    /// `BeforeEventStarted`
    fn before_event_started(&self, cx: &mut Cx) -> R {
        Ok(())
    }
    /// `CalculateVars()`: set the event's dynamic vars (`run::event::set_var`), using its Rng.
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        Ok(())
    }
    /// `AfterEventStarted`
    fn after_event_started(&self, cx: &mut Cx) -> R {
        Ok(())
    }
    /// The event from its first page (`GenerateInitialOptions`) through to `SetEventFinished`,
    /// or up to `run::event::enter_combat`.
    fn run(&self, cx: &mut Cx) -> R;
    /// `CanonicalEncounter` of an event with `LayoutType == EventLayoutType.Combat`: its enemies are
    /// created (HP rolled) as the room is entered.
    fn combat_layout_encounter(&self) -> Option<EncounterId> {
        None
    }
    /// `IsShared`: one instance of the event for the whole party (run for player 0) instead of
    /// one per player.
    fn is_shared(&self) -> bool {
        false
    }
    /// `FakeMerchant.FoulPotionThrown(potion)`: a Foul Potion was thrown during this event.
    fn foul_potion_thrown(&self, cx: &mut Cx) -> R {
        Ok(())
    }
    /// `OnEventFinished()`: called once (`EnsureCleanup`), when the event is set finished.
    fn on_event_finished(&self, cx: &mut Cx) -> R {
        Ok(())
    }
    /// `Resume(exitedRoom)`: continues after a combat the event started.
    fn resume(&self, cx: &mut Cx) -> R {
        Ok(())
    }
}

#[allow(unused_variables)]
pub trait PotionBehavior: Hooks<PotionRef> {
    fn ported(&self) -> bool {
        true
    }
    /// `OnUse`. The potion has already been removed from its slot; `me` is still a valid
    /// selection source (`source: this`) and `id` identifies its class.
    fn on_use(&self, cx: &mut Cx, me: PotionRef, id: PotionId, target: Option<CreatureId>) -> R {
        Ok(())
    }
    fn passes_custom_usability_check(&self, g: &Game, me: PotionRef) -> bool {
        true
    }
    fn target_type(&self, g: &Game, id: PotionId) -> TargetType {
        id.def().target
    }
}

#[allow(unused_variables)]
pub trait OrbBehavior: Hooks<OrbRef> {
    fn ported(&self) -> bool {
        true
    }
    fn passive_val(&self, g: &Game, orb: &OrbInst) -> Dec;
    fn evoke_val(&self, g: &Game, orb: &OrbInst) -> Dec;
    fn before_turn_end_orb_trigger(&self, cx: &mut Cx, me: OrbRef) -> R {
        Ok(())
    }
    fn after_turn_start_orb_trigger(&self, cx: &mut Cx, me: OrbRef) -> R {
        Ok(())
    }
    fn passive(&self, cx: &mut Cx, me: OrbRef, target: Option<CreatureId>) -> R {
        Ok(())
    }
    /// `Evoke`: the orb has been dequeued; returns the creatures it hit.
    fn evoke(&self, cx: &mut Cx, orb: &OrbInst) -> R<Vec<CreatureId>> {
        Ok(Vec::new())
    }
    /// Initial `value` slot for a freshly channeled orb (Dark, Glass).
    fn initial_value(&self) -> Dec {
        Dec::ZERO
    }
}

#[allow(unused_variables)]
pub trait EnchantmentBehavior: Hooks<CardUid> {
    fn ported(&self) -> bool {
        true
    }
    fn can_enchant_card_type(&self, ty: CardType) -> bool {
        true
    }
    fn can_enchant(&self, g: &Game, card: CardUid) -> bool {
        true
    }
    fn on_play(&self, cx: &mut Cx, card: CardUid, play: &CardPlay) -> R {
        Ok(())
    }
    fn recalculate_values(&self, g: &mut Game, card: CardUid) {}
    /// `OnEnchant` / `ModifyCard`
    fn on_enchant(&self, g: &mut Game, card: CardUid) {}
    fn enchant_block_additive(&self, g: &Game, card: CardUid, original: Dec) -> Dec {
        Dec::ZERO
    }
    fn enchant_block_multiplicative(&self, g: &Game, card: CardUid, original: Dec) -> Dec {
        Dec::ONE
    }
    fn enchant_damage_additive(&self, g: &Game, card: CardUid, original: Dec, props: ValueProp) -> Dec {
        Dec::ZERO
    }
    fn enchant_damage_multiplicative(&self, g: &Game, card: CardUid, original: Dec, props: ValueProp) -> Dec {
        Dec::ONE
    }
    fn enchant_play_count(&self, g: &Game, card: CardUid, original: i32) -> i32 {
        original
    }
    fn should_start_at_bottom_of_draw_pile(&self) -> bool {
        false
    }
}

#[allow(unused_variables)]
pub trait AfflictionBehavior: Hooks<CardUid> {
    fn ported(&self) -> bool {
        true
    }
    fn can_afflict_card_type(&self, ty: CardType) -> bool {
        true
    }
    fn can_afflict(&self, g: &Game, card: CardUid) -> bool {
        true
    }
    fn after_applied(&self, g: &mut Game, card: CardUid) {}
    fn before_removed(&self, g: &mut Game, card: CardUid) {}
    fn on_play(&self, cx: &mut Cx, card: CardUid, target: Option<CreatureId>) -> R {
        Ok(())
    }
}

#[allow(unused_variables)]
pub trait MonsterBehavior: Hooks<CreatureId> {
    fn ported(&self) -> bool {
        true
    }
    /// `GenerateMoveStateMachine()`. May pick between a few static graphs based on instance state.
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph;
    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        Ok(())
    }
    fn before_removed_from_room(&self, g: &mut Game, me: CreatureId) {}
    fn should_disappear_from_doom(&self) -> bool {
        true
    }
    fn on_die_to_doom(&self, g: &mut Game, me: CreatureId) {}
}

/// One spawned monster of an encounter.
#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub monster: MonsterId,
    pub slot: Option<&'static str>,
    /// Initial values for `MonsterInst::state` set by the encounter (e.g. `IsFront`).
    pub setup: [i32; 2],
}
impl Spawn {
    pub fn new(monster: MonsterId) -> Spawn {
        Spawn { monster, slot: None, setup: [0; 2] }
    }
    pub fn at(monster: MonsterId, slot: &'static str) -> Spawn {
        Spawn { monster, slot: Some(slot), setup: [0; 2] }
    }
    pub fn with(mut self, i: usize, v: i32) -> Spawn {
        self.setup[i] = v;
        self
    }
}

#[allow(unused_variables)]
pub trait EncounterBehavior: Sync + 'static {
    fn ported(&self) -> bool {
        true
    }
    /// `GenerateMonsters()`; `rng` is the encounter's own Rng (`seed + TotalFloor + hash(id)`).
    fn generate_monsters(&self, g: &Game, rng: &mut crate::dotnet::Rng) -> Vec<Spawn>;
    /// `OnCreatureSpawned` hook the encounter gets for every creature it or a summon creates.
    fn on_creature_spawned(&self, g: &mut Game, creature: CreatureId) {}
    fn should_give_rewards(&self) -> bool {
        true
    }
    /// Override of `MinGoldReward` / `MaxGoldReward` (which then bypasses the ascension scaling
    /// done by the base getters).
    fn gold_reward_range(&self, g: &Game) -> Option<(i32, i32)> {
        None
    }
    /// `CalculateGoldProportion`
    fn gold_proportion(&self, g: &Game) -> f32 {
        crate::combat::default_gold_proportion(g)
    }
}

// ------------------------------------------------------------------ stubs for unported content

pub struct Unported;
impl Hooks<CardUid> for Unported {}
impl Hooks<PowerRef> for Unported {}
impl Hooks<RelicRef> for Unported {}
impl Hooks<PotionRef> for Unported {}
impl Hooks<OrbRef> for Unported {}
impl Hooks<CreatureId> for Unported {}
impl CardBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
}
impl PowerBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
}
impl RelicBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
}
impl PotionBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
}
impl OrbBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
    fn passive_val(&self, _: &Game, _: &OrbInst) -> Dec {
        Dec::ZERO
    }
    fn evoke_val(&self, _: &Game, _: &OrbInst) -> Dec {
        Dec::ZERO
    }
}
impl EnchantmentBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
}
impl AfflictionBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
}
impl MonsterBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _: &Game, _: CreatureId) -> &'static MoveGraph {
        crate::monster::unported_graph()
    }
}
impl EventBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        crate::run::event::finish(cx, "UNPORTED")
    }
}
impl EncounterBehavior for Unported {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _: &Game, _: &mut crate::dotnet::Rng) -> Vec<Spawn> {
        Vec::new()
    }
}

// ------------------------------------------------------------------ registry

pub struct Registry {
    pub cards: Vec<&'static dyn CardBehavior>,
    pub powers: Vec<&'static dyn PowerBehavior>,
    pub relics: Vec<&'static dyn RelicBehavior>,
    pub potions: Vec<&'static dyn PotionBehavior>,
    pub orbs: Vec<&'static dyn OrbBehavior>,
    pub enchantments: Vec<&'static dyn EnchantmentBehavior>,
    pub afflictions: Vec<&'static dyn AfflictionBehavior>,
    pub monsters: Vec<&'static dyn MonsterBehavior>,
    pub encounters: Vec<&'static dyn EncounterBehavior>,
    pub events: Vec<&'static dyn EventBehavior>,
    /// Content-defined predicates for `CardFilter::Custom(i)`.
    pub card_filters: Vec<fn(CardId) -> bool>,
    /// Custom stun moves (`CreatureCmd.Stun(creature, stunMove, ...)`), keyed by the hash of their name.
    pub stun_moves: std::collections::HashMap<i32, crate::monster::MoveFn>,
    pub card_masks: Vec<HookMask>,
    pub power_masks: Vec<HookMask>,
    pub relic_masks: Vec<HookMask>,
    pub potion_masks: Vec<HookMask>,
    pub orb_masks: Vec<HookMask>,
    pub enchantment_masks: Vec<HookMask>,
    pub affliction_masks: Vec<HookMask>,
    /// Union of every enchantment and affliction mask (things that ride on cards).
    pub card_attachment_mask: HookMask,
    pub monster_masks: Vec<HookMask>,
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}

impl Registry {
    /// A registry in which every model is the [`Unported`] stub.
    pub fn new() -> Registry {
        Registry {
            cards: vec![&Unported; CardId::COUNT],
            powers: vec![&Unported; PowerId::COUNT],
            relics: vec![&Unported; RelicId::COUNT],
            potions: vec![&Unported; PotionId::COUNT],
            orbs: vec![&Unported; OrbId::COUNT],
            enchantments: vec![&Unported; EnchantmentId::COUNT],
            afflictions: vec![&Unported; AfflictionId::COUNT],
            monsters: vec![&Unported; MonsterId::COUNT],
            encounters: vec![&Unported; EncounterId::COUNT],
            events: vec![&Unported; EventId::COUNT],
            card_filters: Vec::new(),
            stun_moves: std::collections::HashMap::new(),
            card_masks: Vec::new(),
            power_masks: Vec::new(),
            relic_masks: Vec::new(),
            potion_masks: Vec::new(),
            orb_masks: Vec::new(),
            enchantment_masks: Vec::new(),
            affliction_masks: Vec::new(),
            card_attachment_mask: HookMask::EMPTY,
            monster_masks: Vec::new(),
        }
    }

    pub fn card(&mut self, id: CardId, b: &'static dyn CardBehavior) {
        self.cards[id as usize] = b;
    }
    pub fn power(&mut self, id: PowerId, b: &'static dyn PowerBehavior) {
        self.powers[id as usize] = b;
    }
    pub fn relic(&mut self, id: RelicId, b: &'static dyn RelicBehavior) {
        self.relics[id as usize] = b;
    }
    pub fn potion(&mut self, id: PotionId, b: &'static dyn PotionBehavior) {
        self.potions[id as usize] = b;
    }
    pub fn orb(&mut self, id: OrbId, b: &'static dyn OrbBehavior) {
        self.orbs[id as usize] = b;
    }
    pub fn enchantment(&mut self, id: EnchantmentId, b: &'static dyn EnchantmentBehavior) {
        self.enchantments[id as usize] = b;
    }
    pub fn affliction(&mut self, id: AfflictionId, b: &'static dyn AfflictionBehavior) {
        self.afflictions[id as usize] = b;
    }
    pub fn monster(&mut self, id: MonsterId, b: &'static dyn MonsterBehavior) {
        self.monsters[id as usize] = b;
    }
    pub fn encounter(&mut self, id: EncounterId, b: &'static dyn EncounterBehavior) {
        self.encounters[id as usize] = b;
    }

    pub fn event(&mut self, id: EventId, b: &'static dyn EventBehavior) {
        self.events[id as usize] = b;
    }
    /// Registers a card predicate; returns the index to use in `CardFilter::Custom`.
    pub fn card_filter(&mut self, f: fn(CardId) -> bool) -> u16 {
        self.card_filters.push(f);
        (self.card_filters.len() - 1) as u16
    }

    /// Registers a custom stun move under `name` (e.g. `"BowlbugRock.DizzyMove"`).
    pub fn stun_move(&mut self, name: &'static str, f: crate::monster::MoveFn) {
        self.stun_moves.insert(crate::dotnet::hash::deterministic_hash_code(name), f);
    }

    fn finish(mut self) -> Registry {
        self.card_masks = self.cards.iter().map(|b| b.mask()).collect();
        self.power_masks = self.powers.iter().map(|b| b.mask()).collect();
        self.relic_masks = self.relics.iter().map(|b| b.mask()).collect();
        self.potion_masks = self.potions.iter().map(|b| b.mask()).collect();
        self.orb_masks = self.orbs.iter().map(|b| b.mask()).collect();
        self.enchantment_masks = self.enchantments.iter().map(|b| b.mask()).collect();
        self.affliction_masks = self.afflictions.iter().map(|b| b.mask()).collect();
        let mut attach = HookMask::EMPTY;
        for m in self.affliction_masks.iter().chain(self.enchantment_masks.iter()) {
            attach = attach.union(*m);
        }
        self.card_attachment_mask = attach;
        self.monster_masks = self.monsters.iter().map(|b| b.mask()).collect();
        self
    }
}

static REGISTRY: OnceLock<Registry> = OnceLock::new();

/// Installs the registry. The first call wins; later calls are ignored (tests share one process).
pub fn install(r: Registry) {
    let _ = REGISTRY.set(r.finish());
}

#[inline]
pub fn reg() -> &'static Registry {
    REGISTRY.get().expect("content registry not installed; call sts2::init()")
}

#[inline]
pub fn card_b(id: CardId) -> &'static dyn CardBehavior {
    reg().cards[id as usize]
}
#[inline]
pub fn power_b(id: PowerId) -> &'static dyn PowerBehavior {
    reg().powers[id as usize]
}
#[inline]
pub fn relic_b(id: RelicId) -> &'static dyn RelicBehavior {
    reg().relics[id as usize]
}
#[inline]
pub fn potion_b(id: PotionId) -> &'static dyn PotionBehavior {
    reg().potions[id as usize]
}
#[inline]
pub fn orb_b(id: OrbId) -> &'static dyn OrbBehavior {
    reg().orbs[id as usize]
}
#[inline]
pub fn enchantment_b(id: EnchantmentId) -> &'static dyn EnchantmentBehavior {
    reg().enchantments[id as usize]
}
#[inline]
pub fn affliction_b(id: AfflictionId) -> &'static dyn AfflictionBehavior {
    reg().afflictions[id as usize]
}
#[inline]
pub fn monster_b(id: MonsterId) -> &'static dyn MonsterBehavior {
    reg().monsters[id as usize]
}
#[inline]
pub fn event_b(id: EventId) -> &'static dyn EventBehavior {
    reg().events[id as usize]
}
#[inline]
pub fn encounter_b(id: EncounterId) -> &'static dyn EncounterBehavior {
    reg().encounters[id as usize]
}
