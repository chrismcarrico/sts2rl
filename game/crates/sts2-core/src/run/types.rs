//! Run-layer state: acts and their room sets, odds, relic grab bags, rewards.

use serde::{Deserialize, Serialize};

use crate::gen::*;
use crate::map::{ActMap, MapCoord, MapPointType};
use crate::state::*;
use crate::types::*;

/// `RoomSet` for one act.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct ActState {
    pub id: ActId,
    pub events: Vec<EventId>,
    pub events_visited: i32,
    pub normal_encounters: Vec<EncounterId>,
    pub normal_visited: i32,
    pub elite_encounters: Vec<EncounterId>,
    pub elite_visited: i32,
    pub boss_visited: i32,
    pub boss: Option<EncounterId>,
    pub second_boss: Option<EncounterId>,
    pub ancient: Option<EventId>,
    pub shared_ancient_subset: Vec<EventId>,
}

/// `MapPointHistoryEntry` (only what gameplay reads).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct MapHistoryEntry {
    pub point_type: MapPointType,
    pub rooms: Vec<RoomType>,
}

/// `RelicGrabBag`: per-rarity deques in first-appearance order of the rarity.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct RelicGrabBag {
    pub deques: Vec<(RelicRarity, Vec<RelicId>)>,
    pub original: Vec<RelicId>,
    pub refresh_allowed: bool,
}

/// `CardCreationSource`
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CardCreationSource {
    None,
    Encounter,
    Shop,
    Other,
}

/// `CardRarityOddsType`
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CardRarityOddsType {
    None,
    RegularEncounter,
    EliteEncounter,
    BossEncounter,
    Shop,
    Uniform,
}

bitflags::bitflags! {
    /// `CardCreationFlags`
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
    pub struct CardCreationFlags: u8 {
        const NO_RARITY_MODIFICATION = 1;
        const NO_UPGRADE_ROLL = 2;
        const NO_HOOK_UPGRADES = 4;
        const NO_MODIFY_HOOKS = 8;
        const NO_CARD_POOL_MODIFICATIONS = 0x10;
        const NO_CARD_MODEL_MODIFICATIONS = 0x20;
        const FORCE_RARITY_ODDS_CHANGE = 0x40;
        const IS_CARD_REWARD = 0x80;
    }
}

/// A named predicate over cards, standing in for `CardPoolFilter` closures (so options stay plain data).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CardFilter {
    None,
    Type(CardType),
    Rarity(CardRarity),
    NotRarity(CardRarity),
    TypeAndRarity(CardType, CardRarity),
    /// A filter defined by content: `(owner id, variant)` resolved through `run::card_filter_fn`.
    Custom(u16),
}

/// `CardCreationOptions`
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CardCreationOptions {
    pub card_pools: Vec<CardPoolId>,
    pub filter: CardFilter,
    pub custom_pool: Option<Vec<CardId>>,
    pub source: CardCreationSource,
    pub rarity_odds: CardRarityOddsType,
    pub flags: CardCreationFlags,
    /// `RngOverride`: draw from this player stream instead of `Rewards`.
    pub rng_override: Option<RngSel>,
}

/// Which RNG a reward or card creation draws from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum RngSel {
    Run(Stream),
    /// A stream of a player's `PlayerRngSet`.
    Player(PlayerId, PStream),
    /// The current event's own Rng.
    Event,
}

/// `Reward` and its subclasses.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Reward {
    Gold { min: i32, max: i32, amount: Option<i32>, stolen_back: bool, rng: Option<RngSel> },
    Potion { potion: Option<PotionId>, rng: Option<RngSel> },
    Relic { rarity: RelicRarity, relic: Option<RelicId>, rng: Option<RngSel> },
    Card(CardReward),
    SpecialCard { card: CardUid },
    CardRemoval,
    /// `LinkedRewardSet`: taking one removes the others.
    Linked(Vec<Reward>),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CardReward {
    pub options: CardCreationOptions,
    pub reroll_options: CardCreationOptions,
    pub option_count: usize,
    pub cards: Vec<CardUid>,
    pub manually_set: bool,
    pub rerolled: bool,
    pub can_reroll: bool,
    pub can_skip: bool,
    /// `AfterGenerated += UpgradeCardsInReward`: every freshly generated set of cards is upgraded.
    pub upgrade_after_generated: bool,
    /// The card selection has been opened once (`OnSelect` ran): the reward no longer reacts to newly obtained relics.
    pub was_opened: bool,
}

/// `CardRewardAlternative`
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CardRewardAlt {
    Skip,
    Reroll,
    /// An alternative added by a model through `TryModifyCardRewardAlternatives` (e.g. Pael's Wing).
    Custom { owner: RelicId, completes_reward: bool, ends_selection: bool },
}

/// What the run is currently doing (which decisions are available).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Phase {
    /// Before the run has started.
    NotStarted,
    /// Act 1 is set up; its first room is entered by the next root.
    ActStart,
    /// Choosing the next map point.
    Map,
    /// In a combat.
    Combat,
    /// Inside a room flow that is waiting on a choice (events, shop, rest, treasure, rewards).
    Room,
    /// The run is over.
    Finished { victory: bool },
}

/// What to do when the current combat ends in victory.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum AfterCombat {
    /// A map-point combat: offer room-end rewards, then return to the map (or change act after a boss).
    RoomRewards,
    /// A combat started by an event (`EnterCombatWithoutExitingEvent`).
    /// `owner` is the event's player, who also gets `extra_rewards`.
    Event { event: EventId, owner: PlayerId, extra_rewards: Vec<Reward>, resume: bool },
}

#[derive(PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Run {
    pub acts: Vec<ActState>,
    pub map: Option<ActMap>,
    pub visited: Vec<MapCoord>,
    pub act_floor: i32,
    pub history: Vec<Vec<MapHistoryEntry>>,
    pub visited_events: Vec<EventId>,
    /// `UnknownMapPointOdds._nonEventOdds` (Monster, Elite, Treasure, Shop) as f32 bits.
    pub unknown_odds: [u32; 4],
    pub shared_bag: RelicGrabBag,
    pub started_with_neow: bool,
    /// HP rolled at room entry for the enemies of a combat-layout event, consumed in spawn order
    /// when that fight starts.
    pub prerolled_monster_hp: Vec<i32>,
    /// Relic rewards on offer whose instance is wax (`relic.IsWax = true` before `new RelicReward`).
    pub wax_reward_relics: Vec<RelicId>,
    /// Encounter fields to install when the next combat starts (`event::enter_combat_with`).
    pub pending_encounter_state: Option<[i32; 4]>,
    /// `Combat::encounter_state` of the combat that just ended, for an event resuming after it.
    pub last_encounter_state: [i32; 4],
    pub phase: Phase,
    /// The room type being visited (base room of the map point).
    pub room_type: RoomType,
    pub after_combat: Option<AfterCombat>,
    /// Extra rewards queued for the current combat room (`CombatRoom.ExtraRewards`).
    pub extra_rewards: Vec<(PlayerId, Reward)>,
    /// The event being visited and its state.
    pub event: Option<EventState>,
    /// The event room's `AfterRoomEntered` has fired (the players' event instances share one room).
    pub event_room_entered: bool,
    /// Each player's vote for the next map point while on the map (indexed by player; empty in
    /// single player, where a pick travels at once).
    pub map_votes: Vec<Option<MapCoord>>,
    /// Rewards currently on offer (for observation while a rewards choice is pending).
    pub offered_rewards: Vec<Reward>,
    /// Each player's merchant inventory while the shop room is open (indexed by player).
    pub shops: Vec<Option<super::shop::Shop>>,
    /// Misc run-wide flags set by content (`ExtraRunFields` and similar), named by the porting class.
    pub flags: [i32; 8],
}

/// State of the event being visited (`EventModel` instance fields).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct EventState {
    pub id: EventId,
    /// `EventModel.Owner`: the player the event is run for (player 0 for a shared event).
    pub player: PlayerId,
    /// The event's own Rng (`seed + hash(id)`), recreated on each visit.
    pub rng: crate::dotnet::Rng,
    /// Dynamic vars rolled in `CalculateVars`, by var key.
    /// `DynamicVars` by name (events define keys no other model has).
    pub vars: Vec<(String, crate::dotnet::Dec)>,
    /// `StringVar`s by name: text shown in the event's pages and options, never read by game logic.
    /// A value is plain text, or `@<table>:<key>` for a localization entry (see `event::set_str_var`).
    pub str_vars: Vec<(String, String)>,
    /// Instance fields, named by the porting class.
    pub state: [i32; 8],
    pub cards: Vec<CardUid>,
    pub finished: bool,
    /// Localization key of the current page description.
    pub page: u16,
    /// The page key given to `event::finish` (`SetEventFinished`): the closing description. Display only.
    pub closing_page: Option<String>,
    /// True until the room-entered hook has fired (it fires once the first page exists).
    pub state_pending_enter: bool,
}

pub const UNKNOWN_BASE_ODDS: [f32; 4] = [0.1, -1.0, 0.02, 0.03];
pub const UNKNOWN_ROOM_TYPES: [RoomType; 4] = [RoomType::Monster, RoomType::Elite, RoomType::Treasure, RoomType::Shop];

impl Run {
    pub fn act(&self, g_act_index: i32) -> &ActState {
        &self.acts[g_act_index as usize]
    }
}

crate::state::clone_reusing!(Run { acts, map, visited, act_floor, history, visited_events, unknown_odds, shared_bag, started_with_neow, prerolled_monster_hp, wax_reward_relics, pending_encounter_state, last_encounter_state, phase, room_type, after_combat, extra_rewards, event, event_room_entered, map_votes, offered_rewards, shops, flags });
