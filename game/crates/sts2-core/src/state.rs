//! Whole-game state. Everything here is plain data (no `Rc`, no trait objects) so that
//! `Game: Clone` is a cheap snapshot and `clone_from` reuses allocations.
//!
//! Entities are referred to by small handles rather than references:
//! - [`CreatureId`] indexes `Game::creatures` (slot 0 is always the player).
//! - [`CardUid`] indexes `Game::cards`, an arena shared by deck cards and combat cards.
//! - [`PowerUid`] indexes `Combat::powers`; removed powers stay in the arena (the game
//!   still dispatches hooks to a power removed mid-dispatch).
//! - Relics, potions and orbs are addressed by a monotonically assigned uid.

use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

use crate::dotnet::{Dec, Rng};
use crate::gen::*;
use crate::types::*;

// ------------------------------------------------------------------ handles

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CreatureId(pub u16);
impl CreatureId {
    pub const PLAYER: CreatureId = CreatureId(0);
    #[inline]
    pub fn idx(self) -> usize {
        self.0 as usize
    }
}

/// A player's slot in the run (`Player.SlotIndex` order); player `k` is creature `k`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct PlayerId(pub u8);
impl PlayerId {
    pub const P0: PlayerId = PlayerId(0);
    /// A placeholder left by the single-player port where the right player is still to be
    /// worked out (the multiplayer port replaces every use).
    #[deprecated(note = "MP: pass the right player (usually owner(me))")]
    pub const SOLO: PlayerId = PlayerId(0);
    #[inline]
    pub fn idx(self) -> usize {
        self.0 as usize
    }
    /// The player's creature.
    #[inline]
    pub fn creature(self) -> CreatureId {
        CreatureId(self.0 as u16)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CardUid(pub u32);
impl CardUid {
    #[inline]
    pub fn idx(self) -> usize {
        self.0 as usize
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PowerUid(pub u32);
impl PowerUid {
    #[inline]
    pub fn idx(self) -> usize {
        self.0 as usize
    }
}

/// Handle to a power instance. `owner` is carried for convenience (a power never changes owner).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct PowerRef {
    pub owner: CreatureId,
    pub uid: PowerUid,
}

/// Handles of player-owned models carry their owner in the high bits (player 0's handles are the
/// plain counter values), so the owner is known even after the model has left its container.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RelicRef(pub u16);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PotionRef(pub u16);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OrbRef(pub u32);

pub const MAX_PLAYERS: usize = 4;
impl RelicRef {
    pub fn new(owner: PlayerId, n: u16) -> RelicRef {
        assert!(n < 1 << 14, "relic handles exhausted");
        RelicRef((owner.0 as u16) << 14 | n)
    }
    #[inline]
    pub fn owner(self) -> PlayerId {
        PlayerId((self.0 >> 14) as u8)
    }
}
impl PotionRef {
    pub fn new(owner: PlayerId, n: u16) -> PotionRef {
        assert!(n < 1 << 14, "potion handles exhausted");
        PotionRef((owner.0 as u16) << 14 | n)
    }
    #[inline]
    pub fn owner(self) -> PlayerId {
        PlayerId((self.0 >> 14) as u8)
    }
}
impl OrbRef {
    pub fn new(owner: PlayerId, n: u32) -> OrbRef {
        assert!(n < 1 << 24, "orb handles exhausted");
        OrbRef((owner.0 as u32) << 24 | n)
    }
    #[inline]
    pub fn owner(self) -> PlayerId {
        PlayerId((self.0 >> 24) as u8)
    }
}

/// Any hook listener (`AbstractModel` instance).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ModelRef {
    Power(PowerRef),
    Monster(CreatureId),
    Relic(RelicRef),
    Potion(PotionRef),
    Orb(OrbRef),
    Card(CardUid),
    Affliction(CardUid),
    Enchantment(CardUid),
}

// ------------------------------------------------------------------ cards

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CostKind {
    Absolute,
    Relative,
}

/// `LocalCostModifier`; `expire_turn` / `expire_played` are the `LocalCostModifierExpiration` flags.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CostMod {
    pub amount: i32,
    pub kind: CostKind,
    pub expire_turn: bool,
    pub expire_played: bool,
    pub reduce_only: bool,
}
impl CostMod {
    pub fn modify(&self, current: i32) -> i32 {
        match self.kind {
            CostKind::Absolute => {
                if self.reduce_only {
                    current.min(self.amount)
                } else {
                    self.amount
                }
            }
            CostKind::Relative => {
                if self.reduce_only {
                    current.min(current + self.amount)
                } else {
                    current + self.amount
                }
            }
        }
    }
}

/// `TemporaryCardCost` (star costs).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct TempStarCost {
    pub cost: i32,
    pub clears_turn_end: bool,
    pub clears_when_played: bool,
}

/// `CardEnergyCost`
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct EnergyCost {
    pub canonical: i32,
    pub costs_x: bool,
    pub base: i32,
    pub captured_x: i32,
    pub mods: SmallVec<[CostMod; 2]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct EnchantInst {
    pub id: EnchantmentId,
    pub amount: i32,
    pub disabled: bool,
    pub state: [i32; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct AfflictInst {
    pub id: AfflictionId,
    pub amount: i32,
}

/// Card arena slots that were given to a new card since the current root began (cleared by
/// `Cx::new`), in order. A listener snapshot remembers the length at the time it was taken: a
/// slot that appears after that position no longer holds the card the snapshot saw.
///
/// Bookkeeping, not part of a state's identity (it only matters to dispatches that are running),
/// so it always compares equal and does not contribute to hashes.
#[derive(Default, Debug, Serialize, Deserialize)]
pub struct ReuseLog(pub Vec<u32>);

impl ReuseLog {
    /// Whether slot `c` was reused after the log had `epoch` entries.
    #[inline]
    pub fn reused_since(&self, c: CardUid, epoch: u32) -> bool {
        (epoch as usize) < self.0.len() && self.0[epoch as usize..].contains(&c.0)
    }
}
impl Clone for ReuseLog {
    fn clone(&self) -> ReuseLog {
        ReuseLog(self.0.clone())
    }
    #[inline]
    fn clone_from(&mut self, source: &ReuseLog) {
        self.0.clone_from(&source.0);
    }
}
impl PartialEq for ReuseLog {
    #[inline]
    fn eq(&self, _: &ReuseLog) -> bool {
        true
    }
}
impl Eq for ReuseLog {}
impl std::hash::Hash for ReuseLog {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}

#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CardInst {
    pub id: CardId,
    /// `CardModel.Owner`
    pub owner: PlayerId,
    /// False once the arena slot has been released.
    pub live: bool,
    pub upgrade: u8,
    pub pile: PileType,
    /// `HasBeenRemovedFromState`
    pub removed: bool,
    pub cost: EnergyCost,
    pub base_star_cost: i32,
    pub temp_star_costs: SmallVec<[TempStarCost; 1]>,
    pub last_stars_spent: i32,
    pub base_replay_count: i32,
    /// Local keywords (canonical plus added/removed).
    pub keywords: Keywords,
    /// Dynamic var base values, parallel to `id.def().vars`.
    pub vars: SmallVec<[Dec; 3]>,
    pub exhaust_on_next_play: bool,
    pub single_turn_retain: bool,
    pub single_turn_sly: bool,
    pub clone_of: Option<CardUid>,
    pub is_dupe: bool,
    pub enchant: Option<EnchantInst>,
    pub afflict: Option<AfflictInst>,
    pub current_target: Option<CreatureId>,
    pub current_play_index: i32,
    /// Combat card -> the deck card it was cloned from.
    pub deck_version: Option<CardUid>,
    pub floor_added: i32,
    /// Subclass fields (`[SavedProperty]` and private state), named by the porting class.
    pub state: [i32; 4],
    /// A `decimal` subclass field (Thrash's `_extraDamage`, ...).
    pub dec_state: Dec,
}

impl CardInst {
    /// `canonical.ToMutable()`
    pub fn new(id: CardId) -> CardInst {
        let d = id.def();
        CardInst {
            id,
            owner: PlayerId::P0,
            live: true,
            upgrade: 0,
            pile: PileType::None,
            removed: false,
            cost: EnergyCost {
                canonical: if d.cost_x { 0 } else { d.cost as i32 },
                costs_x: d.cost_x,
                base: if d.cost_x { 0 } else { d.cost as i32 },
                captured_x: 0,
                mods: SmallVec::new(),
            },
            base_star_cost: d.star_cost as i32,
            temp_star_costs: SmallVec::new(),
            last_stars_spent: 0,
            base_replay_count: 0,
            keywords: d.keywords,
            vars: d.vars.iter().map(|v| v.base).collect(),
            exhaust_on_next_play: false,
            single_turn_retain: false,
            single_turn_sly: false,
            clone_of: None,
            is_dupe: false,
            enchant: None,
            afflict: None,
            current_target: None,
            current_play_index: 0,
            deck_version: None,
            floor_added: 0,
            state: [0; 4],
            dec_state: Dec::ZERO,
        }
    }

    #[inline]
    pub fn def(&self) -> &'static CardDef {
        self.id.def()
    }
    #[inline]
    pub fn ty(&self) -> CardType {
        crate::registry::card_b(self.id).card_type(self)
    }
    #[inline]
    pub fn rarity(&self) -> CardRarity {
        self.def().rarity
    }
    #[inline]
    pub fn is_upgraded(&self) -> bool {
        self.upgrade > 0
    }
    #[inline]
    pub fn is_upgradable(&self) -> bool {
        self.upgrade < self.def().max_upgrade
    }
    #[inline]
    pub fn is_clone(&self) -> bool {
        self.clone_of.is_some()
    }
    #[inline]
    pub fn tags(&self) -> Tags {
        self.def().tags
    }
    pub fn var_index(&self, key: Var) -> Option<usize> {
        self.def().vars.iter().position(|v| v.key == key)
    }
    /// `DynamicVars[key].BaseValue`
    #[inline]
    pub fn var(&self, key: Var) -> Dec {
        match self.var_index(key) {
            Some(i) => self.vars[i],
            None => panic!("card {:?} has no var {:?}", self.id, key),
        }
    }
    /// `DynamicVars[key].IntValue`
    #[inline]
    pub fn var_int(&self, key: Var) -> i32 {
        self.var(key).trunc_i32()
    }
    pub fn set_var(&mut self, key: Var, v: Dec) {
        let i = self.var_index(key).unwrap_or_else(|| panic!("card {:?} has no var {:?}", self.id, key));
        // `DynamicVar.BaseValue` setter caps at 999,999,999.
        self.vars[i] = v.min(Dec::from_i32(999_999_999));
    }
    pub fn add_var(&mut self, key: Var, v: Dec) {
        let i = self.var_index(key).unwrap_or_else(|| panic!("card {:?} has no var {:?}", self.id, key));
        self.vars[i] = (self.vars[i] + v).min(Dec::from_i32(999_999_999));
    }
    pub fn var_def(&self, key: Var) -> &'static VarDef {
        self.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("card {:?} has no var {:?}", self.id, key))
    }
    /// `IsBasicStrikeOrDefend`
    pub fn is_basic_strike_or_defend(&self) -> bool {
        self.rarity() == CardRarity::Basic && self.tags().intersects(Tags::STRIKE | Tags::DEFEND)
    }
    /// `TemporaryStarCost` resolution (`CurrentStarCost`).
    pub fn current_star_cost(&self) -> i32 {
        if let Some(t) = self.temp_star_costs.last() {
            if t.cost == 0 && self.base_star_cost < 0 {
                return self.base_star_cost;
            }
            return t.cost;
        }
        self.base_star_cost
    }
}

// ------------------------------------------------------------------ powers, relics, potions, orbs

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct PowerInst {
    pub id: PowerId,
    pub uid: PowerUid,
    pub owner: CreatureId,
    pub amount: i32,
    pub amount_on_turn_start: i32,
    pub skip_next_duration_tick: bool,
    pub applier: Option<CreatureId>,
    pub target: Option<CreatureId>,
    /// True while the power is in its owner's power list.
    pub attached: bool,
    /// `InitInternalData()` fields and other per-instance state, named by the porting class.
    pub data: [i32; 4],
    /// A `decimal` per-instance value that can be fractional (ToricToughness's `Block` var).
    pub dec: Dec,
    /// A card remembered by the power (Nightmare, etc.).
    pub card: Option<CardUid>,
    /// `Dictionary<CardModel, int>`-style per-card state in insertion order (Rupture's in-flight plays, ...).
    pub cards: Vec<(CardUid, i32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct RelicInst {
    pub id: RelicId,
    pub uid: RelicRef,
    pub is_wax: bool,
    pub is_melted: bool,
    pub stack_count: i32,
    pub floor_added: i32,
    /// Counters and `[SavedProperty]` fields, named by the porting class.
    pub state: [i32; 6],
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct PotionInst {
    pub id: PotionId,
    pub uid: PotionRef,
    pub queued: bool,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct OrbInst {
    pub id: OrbId,
    pub uid: OrbRef,
    /// Dark orb's stored evoke value / Glass orb's current passive value.
    pub value: Dec,
}

// ------------------------------------------------------------------ creatures

/// Per-monster move state machine position plus subclass fields.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MonsterInst {
    pub id: MonsterId,
    /// Index of the current state in the monster's move graph (`None` before the first roll).
    pub current: Option<u8>,
    /// `NextMove` (a move state index).
    pub next_move: Option<u8>,
    /// `_performedFirstMove`
    pub performed_first_move: bool,
    /// The current move state's `_performedAtLeastOnce` (reset whenever the state is left).
    pub performed_at_least_once: bool,
    /// Hash of the registered stun move's name while stunned with a custom move.
    pub stun_move: Option<i32>,
    pub spawned_this_turn: bool,
    pub is_performing_move: bool,
    /// `StateLog`: state indices in the order they were landed on.
    pub log: Vec<u8>,
    /// Injected STUNNED state: `Some(follow_up_state)` while stunned.
    pub stunned_follow_up: Option<u8>,
    /// The injected state is a revive move (`REVIVE_MOVE` with a Heal intent), not a stun.
    pub injected_revive: bool,
    /// Subclass fields, named by the porting class.
    pub state: [i32; 8],
}

#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Creature {
    pub block: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub side: CombatSide,
    /// `CombatState != null`
    pub in_combat: bool,
    /// `CombatId`
    pub combat_id: u32,
    /// Index into the encounter's slot list (`Encounter.Slots.IndexOf(SlotName)`); -1 for a null
    /// `SlotName`, `combat::SLOT_UNLISTED` for a name that is not in the list.
    pub slot: i8,
    pub monster: Option<MonsterInst>,
    pub is_player: bool,
    /// The player this creature is (`Creature.Player`).
    pub player: Option<PlayerId>,
    /// `PetOwner != null`
    pub is_pet: bool,
    /// `Creature.PetOwner`
    pub pet_owner: Option<PlayerId>,
    /// Power uids in application order.
    pub powers: SmallVec<[PowerUid; 6]>,
    pub monster_max_hp_before_modification: i32,
    /// `Creature.HpDisplay`
    pub hp_display: HpDisplay,
}

impl Creature {
    #[inline]
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
    #[inline]
    pub fn is_dead(&self) -> bool {
        !self.is_alive()
    }
    #[inline]
    pub fn is_monster(&self) -> bool {
        self.monster.is_some()
    }
    #[inline]
    pub fn is_enemy(&self) -> bool {
        self.side == CombatSide::Enemy
    }
    pub fn monster_id(&self) -> Option<MonsterId> {
        self.monster.as_ref().map(|m| m.id)
    }
}

// ------------------------------------------------------------------ combat history

/// One `CardPlay`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CardPlay {
    pub card: CardUid,
    pub target: Option<CreatureId>,
    pub result_pile: PileType,
    pub resources: ResourceInfo,
    pub is_auto_play: bool,
    pub play_index: i32,
    pub play_count: i32,
    /// Identity of this `CardPlay` object within the combat (C# compares plays by reference).
    pub serial: u32,
}
impl CardPlay {
    pub fn is_first_in_series(&self) -> bool {
        self.play_index == 0
    }
    pub fn is_last_in_series(&self) -> bool {
        self.play_index == self.play_count - 1
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct ResourceInfo {
    pub energy_spent: i32,
    pub energy_value: i32,
    pub stars_spent: i32,
    pub star_value: i32,
}

/// `DamageResult`
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct DamageResult {
    pub receiver: CreatureId,
    pub props: ValueProp,
    pub blocked_damage: i32,
    pub unblocked_damage: i32,
    pub overkill_damage: i32,
    pub was_block_broken: bool,
    pub was_fully_blocked: bool,
    pub was_target_killed: bool,
}
impl DamageResult {
    pub fn total_damage(&self) -> i32 {
        self.blocked_damage + self.unblocked_damage
    }
}

/// Plain data (`Copy`), so the per-action snapshot of the history is a memcpy.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum HistoryKind {
    CardPlayStarted { play: CardPlay },
    CardPlayFinished { play: CardPlay, was_ethereal: bool },
    CardDrawn { card: CardUid, from_hand_draw: bool },
    CardDiscarded { card: CardUid },
    CardExhausted { card: CardUid },
    CardGenerated { card: CardUid, by_player: bool },
    CardAfflicted { card: CardUid, affliction: AfflictionId },
    DamageReceived { result: DamageResult, dealer: Option<CreatureId>, card: Option<CardUid> },
    /// `play` is the serial of the `CardPlay` the block came from (`BlockGainedEntry.CardPlay`).
    BlockGained { receiver: CreatureId, amount: i32, props: ValueProp, card: Option<CardUid>, play: Option<u32> },
    PowerReceived { power: PowerId, power_uid: PowerUid, owner: CreatureId, amount: Dec, applier: Option<CreatureId> },
    /// The attack's damage results are `History::attack_results[results_start..][..results_len]`.
    CreatureAttacked { attacker: Option<CreatureId>, results_start: u32, results_len: u32 },
    EnergySpent { amount: i32 },
    StarsModified { amount: i32 },
    MonsterPerformedMove { monster: CreatureId, move_idx: u8 },
    PotionUsed { potion: PotionId, target: Option<CreatureId> },
    OrbChanneled { orb: OrbId },
    Summoned { amount: i32 },
}

/// `CombatHistoryEntry`: every entry records who acted and when.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub kind: HistoryKind,
    /// `Actor`
    pub actor: Option<CreatureId>,
    pub round: i32,
    pub side: CombatSide,
    /// The player's `TurnNumber` when the entry was recorded.
    pub turn: i32,
}

#[derive(PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct History {
    pub entries: Vec<HistoryEntry>,
    /// Damage results of `CreatureAttacked` entries, stored out of line.
    pub attack_results: Vec<DamageResult>,
}

// ------------------------------------------------------------------ combat

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum TurnPhase {
    None,
    Start,
    AutoPrePlay,
    Play,
    AutoPostPlay,
    End,
}

/// `CombatState` + `PlayerCombatState` + the mutable parts of `CombatManager`.
#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Combat {
    pub encounter: Option<EncounterId>,
    /// A sandbox combat without an encounter that borrows this one's `Slots` for its monsters.
    pub slot_layout: Option<EncounterId>,
    pub room_type: RoomType,
    pub allies: Vec<CreatureId>,
    pub enemies: Vec<CreatureId>,
    pub escaped: Vec<CreatureId>,
    pub next_combat_id: u32,
    pub next_play_serial: u32,
    /// Last `AttackCommand::serial` handed out in this combat.
    pub last_attack_serial: u32,
    pub round: i32,
    pub side: CombatSide,
    pub powers: Vec<PowerInst>,
    /// `PlayerCombatState` of each player, in slot order.
    pub pcs: Vec<PlayerCombat>,
    /// Every card created for this combat (`CombatState._allCards`), for cleanup.
    pub all_cards: Vec<CardUid>,
    pub turn_number: i32,
    pub phase: TurnPhase,
    pub next_orb_uid: u32,
    // CombatManager
    pub in_progress: bool,
    pub is_starting: bool,
    pub pending_loss: bool,
    pub is_enemy_turn_started: bool,
    pub taking_extra_turn: bool,
    pub effect_depth: i32,
    pub history: History,
    /// Encounter-level fields, named by the porting class.
    pub encounter_state: [i32; 4],
    /// `EncounterModel.SpawnedEnemies.Count` (distinct monster classes spawned).
    pub spawned_enemy_count: i32,
    /// `EncounterModel._spawnedEnemies`: the distinct monster classes spawned so far.
    pub spawned_enemy_types: Vec<MonsterId>,
    /// `CombatRoom.GoldProportion` (f32 bits).
    pub gold_proportion: u32,
    /// Set once the combat is over; `victory` says how.
    pub ended: bool,
    pub victory: bool,
}

/// `PlayerCombatState` plus the player's ready flag.
#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize, Default)]
pub struct PlayerCombat {
    pub hand: Vec<CardUid>,
    pub draw: Vec<CardUid>,
    pub discard: Vec<CardUid>,
    pub exhaust: Vec<CardUid>,
    pub play: Vec<CardUid>,
    /// The freshly shuffled order while `ModifyShuffleOrder` listeners run (top first).
    pub shuffle_scratch: Vec<CardUid>,
    pub energy: i32,
    pub stars: i32,
    pub pets: Vec<CreatureId>,
    pub orbs: Vec<OrbInst>,
    pub orb_capacity: i32,
    /// `PlayerCmd.EndTurn` was called: the turn ends once the current action has finished.
    pub ready_to_end_turn: bool,
}

impl PlayerCombat {
    pub fn pile(&self, p: PileType) -> &Vec<CardUid> {
        match p {
            PileType::Hand => &self.hand,
            PileType::Draw => &self.draw,
            PileType::Discard => &self.discard,
            PileType::Exhaust => &self.exhaust,
            PileType::Play => &self.play,
            _ => panic!("not a combat pile: {p:?}"),
        }
    }
    pub fn pile_mut(&mut self, p: PileType) -> &mut Vec<CardUid> {
        match p {
            PileType::Hand => &mut self.hand,
            PileType::Draw => &mut self.draw,
            PileType::Discard => &mut self.discard,
            PileType::Exhaust => &mut self.exhaust,
            PileType::Play => &mut self.play,
            _ => panic!("not a combat pile: {p:?}"),
        }
    }
}

/// `PlayerCombatState.AllPiles` order (also the hook-listener order).
pub const ALL_PILES: [PileType; 5] = [PileType::Hand, PileType::Draw, PileType::Discard, PileType::Exhaust, PileType::Play];
pub const MAX_CARDS_IN_HAND: usize = 10;

// ------------------------------------------------------------------ player and run

/// `RunRngType` in declaration order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Stream {
    UpFront,
    Shuffle,
    UnknownMapPoint,
    CombatCardGeneration,
    CombatPotionGeneration,
    CombatCardSelection,
    CombatEnergyCosts,
    CombatTargets,
    MonsterAi,
    Niche,
    CombatOrbs,
    TreasureRoomRelics,
}
pub const STREAM_NAMES: [&str; 12] = [
    "up_front",
    "shuffle",
    "unknown_map_point",
    "combat_card_generation",
    "combat_potion_generation",
    "combat_card_selection",
    "combat_energy_costs",
    "combat_targets",
    "monster_ai",
    "niche",
    "combat_orbs",
    "treasure_room_relics",
];

/// `PlayerRngType` in declaration order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum PStream {
    Rewards,
    Shops,
    Transformations,
}
pub const PSTREAM_NAMES: [&str; 3] = ["rewards", "shops", "transformations"];

#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Player {
    pub id: PlayerId,
    /// `PlayerRngSet`
    pub rngs: [Rng; 3],
    pub character: CharacterId,
    pub gold: i32,
    pub max_energy: i32,
    pub base_orb_slots: i32,
    pub relics: Vec<RelicInst>,
    pub potions: Vec<Option<PotionInst>>,
    /// Deck cards in deck order.
    pub deck: Vec<CardUid>,
    pub active_for_hooks: bool,
    pub can_remove_potions: bool,
    /// `PlayerOdds.CardRarity.CurrentValue` (f32 bits).
    pub card_rarity_offset: u32,
    /// `PlayerOdds.PotionReward.CurrentValue` (f32 bits).
    pub potion_odds: u32,
    /// `Player.RelicGrabBag`
    pub relic_bag: crate::run::types::RelicGrabBag,
    /// `ExtraPlayerFields.CardShopRemovalsUsed`
    pub card_shop_removals_used: i32,
}

#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Game {
    pub seed_string: String,
    /// `RunRngSet.Seed`
    pub seed: u32,
    pub ascension: u8,
    pub rngs: [Rng; 12],
    /// In slot order; player `k` is creature `k`.
    pub players: Vec<Player>,
    /// Relic and potion handles are numbered across all players, so a handle names one instance.
    pub next_relic_uid: u16,
    pub next_potion_uid: u16,
    /// Slots `0..players.len()` are the players; monsters and pets are appended per combat.
    pub creatures: Vec<Creature>,
    pub cards: Vec<CardInst>,
    /// Union of the hook masks of every card class ever allocated in this game and of every
    /// enchantment and affliction ever attached to one (only grows): lets hook dispatch skip the card
    /// piles for hooks no card here implements. Debug builds verify the skip.
    pub card_hooks: crate::hooks::HookMask,
    /// The same for every other listener kind that has ever been present (powers, monsters, relics,
    /// potions, orbs): a hook outside `card_hooks | other_hooks` has no listener at all. Every place
    /// that adds such a model calls [`Game::note_listener`]; debug builds verify the skip.
    pub other_hooks: crate::hooks::HookMask,
    pub free_cards: Vec<u32>,
    /// Slots reused during the current root; see `ReuseLog`.
    pub reused_cards: ReuseLog,
    pub combat: Option<Box<Combat>>,
    pub act_index: i32,
    pub total_floor: i32,
    /// Set when the player has died (the run is over).
    pub lost: bool,
    /// A relic that has just been removed (and whose it was), kept addressable while its `AfterRemoved` runs.
    pub removed_relic: Option<(PlayerId, RelicInst)>,
    /// Run-layer state (`None` in a sandbox game).
    pub run: Option<Box<crate::run::types::Run>>,
}

impl Game {
    #[inline]
    pub fn creature(&self, c: CreatureId) -> &Creature {
        &self.creatures[c.idx()]
    }
    #[inline]
    pub fn creature_mut(&mut self, c: CreatureId) -> &mut Creature {
        &mut self.creatures[c.idx()]
    }
    #[inline]
    pub fn card(&self, c: CardUid) -> &CardInst {
        &self.cards[c.idx()]
    }
    #[inline]
    pub fn card_mut(&mut self, c: CardUid) -> &mut CardInst {
        &mut self.cards[c.idx()]
    }
    #[inline]
    pub fn combat(&self) -> &Combat {
        self.combat.as_deref().expect("not in combat")
    }
    #[inline]
    pub fn combat_mut(&mut self) -> &mut Combat {
        self.combat.as_deref_mut().expect("not in combat")
    }
    #[inline]
    pub fn in_combat(&self) -> bool {
        self.combat.is_some()
    }
    #[inline]
    pub fn run(&self) -> &crate::run::types::Run {
        self.run.as_deref().expect("not in a run")
    }
    #[inline]
    pub fn run_mut(&mut self) -> &mut crate::run::types::Run {
        self.run.as_deref_mut().expect("not in a run")
    }
    #[inline]
    pub fn in_run(&self) -> bool {
        self.run.is_some()
    }
    #[inline]
    pub fn power(&self, p: PowerRef) -> &PowerInst {
        &self.combat().powers[p.uid.idx()]
    }
    #[inline]
    pub fn power_mut(&mut self, p: PowerRef) -> &mut PowerInst {
        &mut self.combat_mut().powers[p.uid.idx()]
    }
    #[inline]
    pub fn rng(&mut self, s: Stream) -> &mut Rng {
        &mut self.rngs[s as usize]
    }
    #[inline]
    pub fn player_rng(&mut self, p: PlayerId, s: PStream) -> &mut Rng {
        &mut self.players[p.idx()].rngs[s as usize]
    }
    pub fn relic(&self, r: RelicRef) -> Option<&RelicInst> {
        self.players.iter().flat_map(|p| p.relics.iter()).find(|x| x.uid == r).or_else(|| self.removed_relic.as_ref().map(|(_, x)| x).filter(|x| x.uid == r))
    }
    pub fn relic_mut(&mut self, r: RelicRef) -> Option<&mut RelicInst> {
        match self.players.iter_mut().flat_map(|p| p.relics.iter_mut()).find(|x| x.uid == r) {
            Some(x) => Some(x),
            None => self.removed_relic.as_mut().map(|(_, x)| x).filter(|x| x.uid == r),
        }
    }
    /// The player relic `r` belongs to.
    #[inline]
    pub fn relic_owner(&self, r: RelicRef) -> Option<PlayerId> {
        Some(r.owner())
    }
    /// The potion instance behind `p`, in whichever player's belt it is.
    pub fn potion_inst(&self, p: PotionRef) -> Option<&PotionInst> {
        self.players.iter().flat_map(|pl| pl.potions.iter().flatten()).find(|x| x.uid == p)
    }
    /// The player potion `p` belongs to.
    #[inline]
    pub fn potion_owner(&self, p: PotionRef) -> Option<PlayerId> {
        Some(p.owner())
    }
    /// The orb instance behind `o`, in whichever player's queue it is.
    pub fn orb_inst(&self, o: OrbRef) -> Option<&OrbInst> {
        self.combat.as_deref()?.pcs.iter().flat_map(|pc| pc.orbs.iter()).find(|x| x.uid == o)
    }
    /// The player orb `o` belongs to.
    #[inline]
    pub fn orb_owner(&self, o: OrbRef) -> Option<PlayerId> {
        Some(o.owner())
    }
    /// `AscensionHelper.GetValueIfAscension`
    #[inline]
    pub fn asc(&self, v: AscValue) -> i32 {
        v.get(self.ascension)
    }
    #[inline]
    pub fn has_ascension(&self, level: Ascension) -> bool {
        self.ascension >= level as u8
    }

    /// Allocates a card in the arena.
    /// Records that a model with hook mask `mask` now exists in the game.
    #[inline]
    pub fn note_listener(&mut self, mask: crate::hooks::HookMask) {
        self.other_hooks = self.other_hooks.union(mask);
    }

    pub fn alloc_card(&mut self, inst: CardInst) -> CardUid {
        let r = crate::registry::reg();
        self.card_hooks = self.card_hooks.union(r.card_masks[inst.id as usize]);
        // A copy of an enchanted or afflicted card brings its attachments along.
        if let Some(e) = &inst.enchant {
            self.card_hooks = self.card_hooks.union(r.enchantment_masks[e.id as usize]);
        }
        if let Some(a) = &inst.afflict {
            self.card_hooks = self.card_hooks.union(r.affliction_masks[a.id as usize]);
        }
        if let Some(i) = self.free_cards.pop() {
            self.reused_cards.0.push(i);
            self.cards[i as usize] = inst;
            CardUid(i)
        } else {
            self.cards.push(inst);
            CardUid(self.cards.len() as u32 - 1)
        }
    }

    pub fn free_card(&mut self, c: CardUid) {
        let inst = &mut self.cards[c.idx()];
        if inst.live {
            inst.live = false;
            inst.removed = true;
            inst.pile = PileType::None;
            self.free_cards.push(c.0);
        }
    }
}

/// `Clone` with a field-wise `clone_from`, so snapshots reuse their allocations. The exhaustive
/// destructuring makes a newly added field a compile error here instead of a silent omission.
macro_rules! clone_reusing {
    ($Ty:ident { $($f:ident),* $(,)? }) => {
        impl Clone for $Ty {
            fn clone(&self) -> Self {
                let $Ty { $($f),* } = self;
                $Ty { $($f: $f.clone()),* }
            }
            fn clone_from(&mut self, source: &Self) {
                let $Ty { $($f),* } = source;
                $(self.$f.clone_from($f);)*
            }
        }
    };
}
pub(crate) use clone_reusing;
impl Clone for Game {
    fn clone(&self) -> Self {
        let Game { seed_string, seed, ascension, rngs, players, next_relic_uid, next_potion_uid, creatures, cards, card_hooks, other_hooks, free_cards, reused_cards, combat, act_index, total_floor, lost, removed_relic, run } = self;
        Game {
            seed_string: seed_string.clone(),
            seed: *seed,
            ascension: *ascension,
            rngs: rngs.clone(),
            players: players.clone(),
            next_relic_uid: *next_relic_uid,
            next_potion_uid: *next_potion_uid,
            creatures: creatures.clone(),
            cards: cards.clone(),
            card_hooks: *card_hooks,
            other_hooks: *other_hooks,
            free_cards: free_cards.clone(),
            reused_cards: reused_cards.clone(),
            combat: combat.clone(),
            act_index: *act_index,
            total_floor: *total_floor,
            lost: *lost,
            removed_relic: removed_relic.clone(),
            run: run.clone(),
        }
    }
    /// Field-wise, reusing allocations (see `clone_reusing!`); the card arena is the bulk of a
    /// snapshot and is copied bitwise where that is possible.
    fn clone_from(&mut self, source: &Self) {
        let Game { seed_string, seed, ascension, rngs, players, next_relic_uid, next_potion_uid, creatures, cards, card_hooks, other_hooks, free_cards, reused_cards, combat, act_index, total_floor, lost, removed_relic, run } = source;
        self.seed_string.clone_from(seed_string);
        self.seed.clone_from(seed);
        self.ascension.clone_from(ascension);
        self.rngs.clone_from(rngs);
        self.players.clone_from(players);
        self.next_relic_uid = *next_relic_uid;
        self.next_potion_uid = *next_potion_uid;
        self.creatures.clone_from(creatures);
        clone_cards_from(&mut self.cards, cards);
        self.card_hooks.clone_from(card_hooks);
        self.other_hooks.clone_from(other_hooks);
        self.free_cards.clone_from(free_cards);
        self.reused_cards.clone_from(reused_cards);
        self.combat.clone_from(combat);
        self.act_index.clone_from(act_index);
        self.total_floor.clone_from(total_floor);
        self.lost.clone_from(lost);
        self.removed_relic.clone_from(removed_relic);
        self.run.clone_from(run);
    }
}

impl CardInst {
    /// True when the card owns no heap memory, so its bytes are the whole value. The destructuring
    /// is exhaustive and every field other than the three small vectors must be `Copy`: a new field
    /// that owns memory fails to compile here.
    #[inline]
    fn is_plain(&self) -> bool {
        fn plain<T: Copy>(_: &T) {}
        fn plain_items<A: smallvec::Array>(v: &SmallVec<A>) -> bool
        where
            A::Item: Copy,
        {
            !v.spilled()
        }
        let CardInst {
            id,
            owner,
            live,
            upgrade,
            pile,
            removed,
            cost: EnergyCost { canonical, costs_x, base, captured_x, mods },
            base_star_cost,
            temp_star_costs,
            last_stars_spent,
            base_replay_count,
            keywords,
            vars,
            exhaust_on_next_play,
            single_turn_retain,
            single_turn_sly,
            clone_of,
            is_dupe,
            enchant,
            afflict,
            current_target,
            current_play_index,
            deck_version,
            floor_added,
            state,
            dec_state,
        } = self;
        plain(id);
        plain(owner);
        plain(live);
        plain(upgrade);
        plain(pile);
        plain(removed);
        plain(canonical);
        plain(costs_x);
        plain(base);
        plain(captured_x);
        plain(base_star_cost);
        plain(last_stars_spent);
        plain(base_replay_count);
        plain(keywords);
        plain(exhaust_on_next_play);
        plain(single_turn_retain);
        plain(single_turn_sly);
        plain(clone_of);
        plain(is_dupe);
        plain(enchant);
        plain(afflict);
        plain(current_target);
        plain(current_play_index);
        plain(deck_version);
        plain(floor_added);
        plain(state);
        plain(dec_state);
        plain_items(mods) && plain_items(temp_star_costs) && plain_items(vars)
    }
}

/// `dst.clone_from(src)` for the card arena.
fn clone_cards_from(dst: &mut Vec<CardInst>, src: &[CardInst]) {
    dst.truncate(src.len());
    let n = dst.len();
    for (d, s) in dst.iter_mut().zip(src) {
        if d.is_plain() && s.is_plain() {
            // SAFETY: neither value owns heap memory (`is_plain`), so overwriting `d` without
            // dropping it leaks nothing and the copied bytes of `s` alias nothing. Both are valid,
            // distinct `CardInst`s.
            unsafe { std::ptr::copy_nonoverlapping(s as *const CardInst, d as *mut CardInst, 1) }
        } else {
            d.clone_from(s);
        }
    }
    dst.extend_from_slice(&src[n..]);
}
clone_reusing!(PlayerCombat { hand, draw, discard, exhaust, play, shuffle_scratch, energy, stars, pets, orbs, orb_capacity, ready_to_end_turn });
clone_reusing!(Player { id, rngs, character, gold, max_energy, base_orb_slots, relics, potions, deck, active_for_hooks, can_remove_potions, card_rarity_offset, potion_odds, relic_bag, card_shop_removals_used });
clone_reusing!(Combat { encounter, slot_layout, room_type, allies, enemies, escaped, next_combat_id, next_play_serial, last_attack_serial, round, side, powers, pcs, all_cards, turn_number, phase, next_orb_uid, in_progress, is_starting, pending_loss, is_enemy_turn_started, taking_extra_turn, effect_depth, history, encounter_state, spawned_enemy_count, spawned_enemy_types, gold_proportion, ended, victory });

impl Clone for History {
    fn clone(&self) -> Self {
        History { entries: self.entries.clone(), attack_results: self.attack_results.clone() }
    }
    /// Reuses the allocations; both vectors hold `Copy` data.
    fn clone_from(&mut self, source: &Self) {
        self.entries.clear();
        self.entries.extend_from_slice(&source.entries);
        self.attack_results.clear();
        self.attack_results.extend_from_slice(&source.attack_results);
    }
}

impl History {
    /// The damage results of a `HistoryKind::CreatureAttacked` entry.
    pub fn results_of(&self, entry: &HistoryEntry) -> &[DamageResult] {
        match entry.kind {
            HistoryKind::CreatureAttacked { results_start, results_len, .. } => &self.attack_results[results_start as usize..(results_start + results_len) as usize],
            _ => &[],
        }
    }
}
clone_reusing!(CardInst { id, owner, live, upgrade, pile, removed, cost, base_star_cost, temp_star_costs, last_stars_spent, base_replay_count, keywords, vars, exhaust_on_next_play, single_turn_retain, single_turn_sly, clone_of, is_dupe, enchant, afflict, current_target, current_play_index, deck_version, floor_added, state, dec_state });
clone_reusing!(Creature { block, hp, max_hp, side, in_combat, combat_id, slot, monster, is_player, player, is_pet, pet_owner, powers, monster_max_hp_before_modification, hp_display });
