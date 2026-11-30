//! The run-log format. See `README.md` in this crate for the layout of a batch directory and a
//! walk through one run document.
//!
//! Conventions:
//! - Content is named by its engine id (`Bash`, `Anchor`, `JawWorm`); a card is named by its key,
//!   the id plus `+` for one upgrade or `+N` for more (`Bash+`). Every id used in a run has an
//!   entry in [`RunDoc::glossary`] with its display name and text, so a run file stands alone.
//! - Creatures in a fight are named by their combat id `cid` (players are `0..players`);
//!   [`Combat::creatures`] says who each one is.
//! - Every engine step of the run appears exactly once: as a [`CombatAction`], as one of the steps
//!   of a [`Decision`], or as a [`Step`]. [`RunDoc::actions`] lists them all in order, enough to
//!   replay the run.
//! - Events say what caused them (`by`) and what modified their amount (`mods`); see the
//!   README's Attribution section.
//! - Actions are written as short codes (see [`crate::codes`]): `play:2>5` (play hand card 2 at
//!   creature 5), `potion:0`, `end_turn`, `select:1`, `confirm`, `skip`, `travel:3,4`.
//!
//! Bump [`SCHEMA_VERSION`] when a field changes meaning or is removed.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 4;

fn is_false(b: &bool) -> bool {
    !*b
}

// ------------------------------------------------------------------ batch files

/// `manifest.json`: how a batch was made, and how far it got.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Manifest {
    pub schema_version: u32,
    pub batch_id: String,
    pub created_unix: u64,
    pub git_sha: Option<String>,
    /// The command line that made the batch.
    pub command: Vec<String>,
    /// Policy name as given on the command line (`mix` names several).
    pub policy: String,
    pub spec: BatchSpec,
    pub status: BatchStatus,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BatchSpec {
    pub runs: u64,
    pub first_seed: u64,
    pub seed_prefix: String,
    pub players: usize,
    pub characters: Vec<String>,
    pub ascensions: Vec<u8>,
    pub max_steps: u64,
    /// Wall-clock budget per run (0: none).
    pub max_run_secs: f64,
    /// Augments every run got (`--augment` specs; a policy can add its own, see `RunHeader`).
    #[serde(default)]
    pub augments: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct BatchStatus {
    pub finished: bool,
    pub completed: u64,
    /// Runs that panicked (engine bugs); they have no files.
    pub crashed: Vec<u64>,
    pub wall_s: f64,
}

/// One line of `index.jsonl`: a finished run's header and summary, and where its document is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct IndexEntry {
    #[serde(flatten)]
    pub header: RunHeader,
    pub summary: RunSummary,
    /// Path of the run document, relative to the batch directory.
    pub file: String,
}

// ------------------------------------------------------------------ the run document

/// `runs/<run_id>.json.gz`: everything about one run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RunDoc {
    pub schema_version: u32,
    #[serde(flatten)]
    pub header: RunHeader,
    pub summary: RunSummary,
    /// One per act entered, in order.
    pub acts: Vec<ActMap>,
    /// One per floor entered, in order.
    pub floors: Vec<Floor>,
    /// Every step as `[player, action code]`, in order (replay).
    pub actions: Vec<(u8, String)>,
    pub glossary: Glossary,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RunHeader {
    pub batch_id: String,
    pub run_id: u64,
    pub seed: String,
    pub ascension: u8,
    /// Characters by seat.
    pub characters: Vec<String>,
    pub policy: PolicyInfo,
    /// Changes to the run's setup that are not part of the game (test settings), in the order
    /// applied. Empty for an ordinary run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub augments: Vec<Augment>,
}

/// One augment of a run (see `crate::augments`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Augment {
    /// `tanky`, ...
    pub name: String,
    /// Its settings (`{"hp": 2000000}` for tanky).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
    /// The measures it makes incomparable with ordinary runs (`hp`, ...).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affects: Vec<String>,
}

/// What played the run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PolicyInfo {
    pub name: String,
    /// `scripted`, or later `agent`.
    pub kind: String,
    /// Anything else the policy wants to note (an agent's checkpoint, say).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RunSummary {
    /// `victory`, `defeat`, `truncated` (stopped by the step or time budget) or `stuck` (not
    /// lost, but the engine offered nothing to do: an engine bug).
    pub outcome: String,
    /// Last floor reached.
    pub floor: i32,
    /// 1-based act the run ended in.
    pub act: i32,
    pub bosses_slain: i32,
    pub elites_slain: i32,
    pub combats: u32,
    pub combats_won: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub death: Option<Death>,
    pub steps: u64,
    /// Not deterministic; ignored by replay checks.
    pub wall_ms: f64,
    pub final_state_hash: String,
    pub players: Vec<PlayerEnd>,
    /// Content the run met that the simulator has not ported yet (it does nothing in play), as
    /// `kind:Id`. Results of such runs may be skewed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unported: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Death {
    pub floor: i32,
    pub room: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encounter: Option<String>,
    /// The event, when an event option ended the run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
}

/// A player at the end of the run, with totals over its fights.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PlayerEnd {
    pub seat: u8,
    pub character: String,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    pub alive: bool,
    pub deck: Vec<DeckCard>,
    pub relics: Vec<RelicState>,
    pub potions: Vec<Option<String>>,
    pub damage_dealt: i64,
    pub damage_taken: i64,
    pub cards_played: u32,
    /// Its sources summed over the run's fights, most damage first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceStat>,
}

// ------------------------------------------------------------------ maps

/// The map of one act (as it stood when the act was left) and the path taken through it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ActMap {
    /// 1-based.
    pub act: i32,
    pub id: String,
    pub points: Vec<MapPoint>,
    /// Indices into `points`.
    pub start: u16,
    pub boss: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_boss: Option<u16>,
    /// The points travelled to, in order.
    pub path: Vec<PathStep>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct MapPoint {
    pub col: i32,
    pub row: i32,
    /// `Monster`, `Elite`, `Unknown` (a `?`), `Shop`, `RestSite`, `Treasure`, `Boss`, `Ancient`.
    pub ty: String,
    /// Indices into the act's `points`.
    pub children: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PathStep {
    pub col: i32,
    pub row: i32,
    pub floor: i32,
}

// ------------------------------------------------------------------ floors

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Floor {
    pub floor: i32,
    /// 1-based.
    pub act: i32,
    /// The map point, when the floor was reached by travelling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coord: Option<[i32; 2]>,
    /// Its map type (a `?` stays `Unknown`; `room` says what it turned out to be).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<String>,
    /// The room type: `Monster`, `Elite`, `Boss`, `Event`, `Shop`, `RestSite`, `Treasure`, ...
    pub room: String,
    /// The first fight on the floor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encounter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// First and last step taken on the floor.
    pub steps: [u64; 2],
    /// Each player on arriving and on leaving.
    pub enter: Vec<PlayerState>,
    pub exit: Vec<PlayerState>,
    /// What changed between `enter` and `exit`, for the players something changed for.
    pub changes: Vec<Changes>,
    /// What happened, in order.
    pub items: Vec<Item>,
}

/// A player's resources outside of a fight.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PlayerState {
    pub seat: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    /// In deck order.
    pub deck: Vec<DeckCard>,
    pub relics: Vec<RelicState>,
    /// By belt slot.
    pub potions: Vec<Option<String>>,
}

/// One card in a deck.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct DeckCard {
    pub key: String,
    /// Which copy this is: unique within the run, kept through upgrades and enchantments, so one
    /// copy can be followed from the floor it was added on. Fight cards point back at it
    /// ([`HandCard::copy`], [`CombatAction::copy`]).
    pub copy: u32,
    /// Enchantments and afflictions, as shown on the card (`Sharp 2`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<String>,
}

/// One relic a player holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct RelicState {
    pub key: String,
    /// The counter shown on it, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counter: Option<i32>,
    /// Shown as used up (greyed out).
    #[serde(default, skip_serializing_if = "is_false")]
    pub used_up: bool,
}

/// The difference between two [`PlayerState`]s of one player.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Changes {
    pub seat: u8,
    #[serde(default)]
    pub hp: i32,
    #[serde(default)]
    pub max_hp: i32,
    #[serde(default)]
    pub gold: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards_added: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards_removed: Vec<String>,
    /// Cards whose upgrade went up, by their new key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards_upgraded: Vec<String>,
    /// Cards whose enchantments or afflictions changed, by key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards_modded: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relics_added: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relics_removed: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub potions_added: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub potions_removed: Vec<String>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.hp == 0
            && self.max_hp == 0
            && self.gold == 0
            && self.cards_added.is_empty()
            && self.cards_removed.is_empty()
            && self.cards_upgraded.is_empty()
            && self.cards_modded.is_empty()
            && self.relics_added.is_empty()
            && self.relics_removed.is_empty()
            && self.potions_added.is_empty()
            && self.potions_removed.is_empty()
    }
}

/// One thing that happened on a floor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Item {
    Decision(Decision),
    Combat(Combat),
    Step(Step),
}

// ------------------------------------------------------------------ decisions

/// A choice outside of a fight: where to go on the map, a reward, a rest site, a shop purchase,
/// an event option, a card to remove or upgrade, ...
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Decision {
    /// The engine's `SelectKind` (`CardReward`, `Rewards`, `RestSite`, `Shop`, `Event`,
    /// `DeckForRemoval`, ...), or `Map`.
    pub kind: String,
    pub player: u8,
    /// The screen's heading.
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// What asked: the event, relic or card, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// An event page's text (each page of an event is its own decision).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// The text an event closed with, on the decision that ended it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closing: Option<String>,
    /// The deciding player just before deciding.
    pub hp: i32,
    pub max_hp: i32,
    pub gold: i32,
    pub options: Vec<OptionInfo>,
    /// How many options may be picked.
    pub min: u16,
    pub max: u16,
    pub can_skip: bool,
    /// Indices into `options`, in pick order.
    pub picked: Vec<u16>,
    /// Declined with nothing picked.
    pub skipped: bool,
    /// The decision was still open when the run ended.
    #[serde(default, skip_serializing_if = "is_false")]
    pub unfinished: bool,
    /// What changed from just before the decision to just after it (all players).
    pub changes: Vec<Changes>,
    /// The engine steps that made the decision (several for a multi-pick).
    pub steps: Vec<StepInfo>,
    /// What the steps did (gold, relics, ...).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct OptionInfo {
    pub label: String,
    /// `card`, `card_reward`, `bundle`, `relic`, `potion`, `gold`, `remove_card`, `skip`,
    /// `reroll`, `alt`, `shop_card`, `shop_relic`, `shop_potion`, `shop_removal`, `rest`,
    /// `event_option`, `text`, `cell`, `linked`, `map`, `option`.
    pub kind: String,
    /// The card key, relic, potion, rest option, event option key or map point type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Cards inside a card reward or bundle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cards: Option<Vec<String>>,
    /// A relic an event option grants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relic: Option<String>,
    /// Shop price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<i32>,
    /// Gold amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i32>,
    /// Map point or grid cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[i32; 2]>,
    /// A description (event and rest options).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Locked or not affordable.
    #[serde(default, skip_serializing_if = "is_false")]
    pub disabled: bool,
}

/// One engine step: what could be done and what was done.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct StepInfo {
    pub step: u64,
    /// The legal actions, as codes.
    pub legal: Vec<String>,
    /// Index into `legal`.
    pub taken: u16,
    /// The policy's view of the step (agents), aligned with `legal`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<PolicyOutput>,
}

/// What an agent thought of a step. Unused by scripted policies.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PolicyOutput {
    /// Probability of each legal action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probs: Option<Vec<f32>>,
    /// The value estimate of the state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<serde_json::Value>,
}

/// A step that is neither a fight action nor part of a decision (using a potion on a room
/// screen, say).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Step {
    pub player: u8,
    pub label: String,
    #[serde(flatten)]
    pub info: StepInfo,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
}

// ------------------------------------------------------------------ combat

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Combat {
    /// 0-based index of the fight in the run.
    pub idx: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encounter: Option<String>,
    pub room: String,
    /// Distinct monster ids that took part, spawned ones included.
    pub enemies: Vec<String>,
    /// `win`, `loss` or `unfinished` (the run stopped during it).
    pub result: String,
    pub rounds: i32,
    pub players: Vec<CombatPlayer>,
    /// Everyone who took part, by combat id.
    pub creatures: Vec<CreatureInfo>,
    /// What the enemies' moves and powers did.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enemy_sources: Vec<SourceStat>,
    /// What happened before the first action (relics, opening draws, intents).
    pub start_events: Vec<Event>,
    pub actions: Vec<CombatAction>,
}

/// One player's numbers over a fight.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CombatPlayer {
    pub seat: u8,
    pub hp_start: i32,
    pub hp_end: i32,
    pub max_hp: i32,
    /// Damage dealt to enemies by the player's sources (its cards, relics, potions, orbs, pets
    /// and the powers it applied), blocked + unblocked: the sum of its `sources` damage.
    pub damage_dealt: i64,
    /// Unblocked damage received.
    pub damage_taken: i64,
    /// Damage absorbed by block.
    pub damage_blocked: i64,
    /// Block the player received (from anyone; its `sources` count block it gave).
    pub block_gained: i64,
    pub cards_played: u32,
    pub energy_spent: i64,
    pub potions_used: u32,
    pub kills: u32,
    /// The player's sources (its cards, relics, potions, orbs, the powers it applied), most
    /// damage first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceStat>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CreatureInfo {
    pub cid: u16,
    /// `player`, `pet` or `monster`.
    pub kind: String,
    /// The seat of a player, or of a pet's owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monster: Option<String>,
}

/// One step taken during a fight, with the board as it was just before.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CombatAction {
    pub player: u8,
    pub round: i32,
    /// `play`, `potion`, `discard_potion`, `end_turn`, or for a choice made inside the fight
    /// (pick cards from the hand, a pile, a generated set) `select`, `deselect`, `confirm`, `skip`.
    pub kind: String,
    /// The card played (its key and uid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uid: Option<u32>,
    /// The deck copy the played card came from ([`DeckCard::copy`]); none for generated cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub potion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<u16>,
    /// The open choice, for choice steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<ChoiceCtx>,
    #[serde(flatten)]
    pub info: StepInfo,
    pub state: CombatState,
    /// What the step did, in order. The step that ends a turn also holds the enemies' turn.
    pub events: Vec<Event>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ChoiceCtx {
    pub kind: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    pub options: Vec<String>,
    pub min: u16,
    pub max: u16,
    /// Picks made before this step.
    pub picked: Vec<u16>,
}

/// The board just before a fight action.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CombatState {
    pub players: Vec<CombatPlayerState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pets: Vec<CreatureState>,
    pub enemies: Vec<CreatureState>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CombatPlayerState {
    pub seat: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub energy: i32,
    pub max_energy: i32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub stars: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub powers: Vec<PowerState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub orbs: Vec<OrbState>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub orb_slots: i32,
    pub hand: Vec<HandCard>,
    /// Pile sizes.
    pub draw: u32,
    pub discard: u32,
    pub exhaust: u32,
    /// What the piles hold, on the player's first action of each round (pile sizes can reach
    /// thousands of generated cards in long fights; the `draw`/`move` events say what changes
    /// in between).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piles: Option<Piles>,
    /// The relics with their counters, when they differ from the last time they were recorded in
    /// this fight (always on the player's first action); carry the last one forward.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relics: Option<Vec<RelicState>>,
    pub potions: Vec<Option<String>>,
    /// Already ended its turn (co-op: waiting on the others).
    #[serde(default, skip_serializing_if = "is_false")]
    pub ended_turn: bool,
}

fn is_zero(n: &i32) -> bool {
    *n == 0
}

/// Pile contents as card key -> count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Piles {
    pub draw: BTreeMap<String, u32>,
    pub discard: BTreeMap<String, u32>,
    pub exhaust: BTreeMap<String, u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct HandCard {
    pub card: String,
    pub uid: u32,
    /// The deck copy it came from ([`DeckCard::copy`]); none for generated cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<u32>,
    /// The cost on the card's face (`X`, a number, or empty for unplayable cards; `★` for stars).
    pub cost: String,
    pub playable: bool,
    /// Enchantments and afflictions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct CreatureState {
    pub cid: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monster: Option<String>,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub powers: Vec<PowerState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intents: Vec<IntentState>,
    /// Display name of the next move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_move: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct PowerState {
    pub id: String,
    pub amount: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct IntentState {
    /// `attack`, `death_blow`, `buff`, `debuff`, `defend`, `status`, `summon`, `stun`, `sleep`,
    /// `heal`, `card_debuff`, `escape`, `unknown`.
    pub kind: String,
    /// Damage per hit after modifiers, against each player by seat (attacks only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage: Vec<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hits: Option<i32>,
    /// Status cards it adds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cards: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct OrbState {
    pub id: String,
    pub passive: f64,
    pub evoke: f64,
}

/// Something a step did, and what did it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Event {
    #[serde(flatten)]
    pub ev: Ev,
    /// The card, relic, power, potion, orb or monster whose effect this was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Source>,
    /// What changed the amount (damage, block, energy, gold, a turn's draw): Strength,
    /// Vulnerable, a relic, ...
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<Source>,
}

/// A model that caused or modified something.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Source {
    /// `card`, `relic`, `power`, `potion`, `orb`, `monster`, `enchantment`, `affliction`.
    pub kind: String,
    /// Its id (a card's key).
    pub id: String,
    /// The player it belongs to or works for: a card's, relic's, potion's or orb's owner, a
    /// power's applier (or owner) when that is a player or pet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seat: Option<u8>,
    /// The creature: a power's owner, a monster.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cid: Option<u16>,
}

/// What one source did over a fight (or, summed, over a run).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct SourceStat {
    pub kind: String,
    pub id: String,
    /// Damage dealt to enemies (blocked + unblocked).
    #[serde(default, skip_serializing_if = "is_zero64")]
    pub damage: i64,
    /// Unblocked damage dealt to players.
    #[serde(default, skip_serializing_if = "is_zero64")]
    pub damage_to_players: i64,
    /// Block given to players.
    #[serde(default, skip_serializing_if = "is_zero64")]
    pub block: i64,
    #[serde(default, skip_serializing_if = "is_zero64")]
    pub heal: i64,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub kills: u32,
    /// Times it ran and did something (a card play, a relic or power going off).
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub triggers: u32,
    /// Amounts it changed: damage, block, energy, gold, a turn's draw.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub modified: u32,
}

fn is_zero64(n: &i64) -> bool {
    *n == 0
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// Something the engine reported a step did. Creatures are combat ids.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Ev {
    /// A card was played (`seat`: its owner).
    Play { card: String, uid: u32, seat: u8, #[serde(default, skip_serializing_if = "Option::is_none")] target: Option<u16> },
    Draw { card: String },
    /// A card changed piles (`hand`, `draw`, `discard`, `exhaust`, `play`, `deck`, ...).
    Move { card: String, from: String, to: String },
    Shuffle,
    Damage { #[serde(default, skip_serializing_if = "Option::is_none")] src: Option<u16>, tgt: u16, blocked: i32, unblocked: i32, #[serde(default, skip_serializing_if = "is_false")] killed: bool },
    Block { tgt: u16, amount: i32 },
    Heal { tgt: u16, amount: i32 },
    MaxHp { tgt: u16, delta: i32 },
    /// A power changed by `amount` to `total`.
    Power { tgt: u16, id: String, amount: i32, total: i32 },
    PowerRemoved { tgt: u16, id: String },
    Died { cid: u16 },
    Spawn { cid: u16, #[serde(default, skip_serializing_if = "Option::is_none")] monster: Option<String> },
    /// A monster performed a move (its display name).
    MonsterMove { cid: u16, monster: String, name: String },
    Energy { delta: i32 },
    /// A player's turn-start draw is `count` cards; only logged when something changed it (see `mods`).
    HandDraw { seat: u8, count: i32 },
    Stars { delta: i32 },
    Gold { delta: i32 },
    /// A side's turn began (`player` or `enemy`).
    Turn { side: String, round: i32 },
    CombatStart,
    CombatEnd { victory: bool },
    Potion { id: String },
    Relic { id: String },
    Channel { orb: String },
    Evoke { orb: String },
    Text { text: String },
}

// ------------------------------------------------------------------ glossary

/// Display names and descriptions of every id a run uses, by category and id (cards by key).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Glossary {
    pub cards: BTreeMap<String, Entry>,
    pub relics: BTreeMap<String, Entry>,
    pub potions: BTreeMap<String, Entry>,
    pub powers: BTreeMap<String, Entry>,
    pub orbs: BTreeMap<String, Entry>,
    pub monsters: BTreeMap<String, Entry>,
    pub encounters: BTreeMap<String, Entry>,
    pub events: BTreeMap<String, Entry>,
    pub acts: BTreeMap<String, Entry>,
    pub characters: BTreeMap<String, Entry>,
    #[serde(default)]
    pub enchantments: BTreeMap<String, Entry>,
    #[serde(default)]
    pub afflictions: BTreeMap<String, Entry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Entry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Card type, power type (`buff`/`debuff`), ...
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rarity: Option<String>,
    /// A card's cost as printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Not ported to the simulator yet: it does nothing in play.
    #[serde(default, skip_serializing_if = "is_false")]
    pub unported: bool,
}
