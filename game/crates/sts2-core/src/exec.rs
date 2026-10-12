//! Execution kernel: the `Cx` context threaded through all effect code, and the
//! suspend/replay mechanism for mid-effect player choices.
//!
//! Effect code is ordinary synchronous Rust returning [`R`]. When it needs a player
//! decision it calls [`Cx::choose`]. If the answer was already recorded it is returned
//! and execution continues; otherwise the request is stored and `Err(Suspend)` unwinds
//! to the engine, which later restores the pre-root snapshot, appends the answer and
//! re-runs the root. RNG state is part of the snapshot, so the replay is identical.

use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

use crate::state::*;
use crate::types::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Interrupt {
    /// A player choice is required; unwind to the engine.
    Suspend,
    /// The flow that was running no longer applies (the player died, or the room changed under a
    /// choice loop): unwind to the root, which then completes normally.
    Abort,
}

pub type R<T = ()> = Result<T, Interrupt>;

/// What kind of selection screen a choice corresponds to (for agents and the TUI).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SelectKind {
    Hand,
    HandForDiscard,
    HandForUpgrade,
    CombatPile,
    ChooseACard,
    SimpleGrid,
    SimpleGridForRewards,
    ChooseABundle,
    DeckForUpgrade,
    DeckForTransformation,
    DeckForEnchantment,
    DeckForRemoval,
    DeckGeneric,
    ChooseARelic,
    /// A generic indexed choice (event-like option lists raised from inside effects).
    Options,
    /// The rewards screen: take a reward, or skip to proceed.
    Rewards,
    /// A card reward: pick a card or an alternative (skip, reroll, ...).
    CardReward,
    /// The merchant: buy an entry, or skip to leave.
    Shop,
    /// A rest site: pick an option, or skip to proceed once allowed.
    RestSite,
    /// A treasure chest's relic: take it or skip.
    Treasure,
    /// An event page: pick an option.
    Event,
    /// Potion slots are full: pick a potion to discard to make room, or skip to cancel.
    DiscardPotion,
}

/// One non-card option of a choice (rewards, shop entries, event options, ...).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ChoiceItem {
    Card(CardUid),
    /// A card reward (opens a card selection when taken).
    CardPack(Vec<CardUid>),
    Relic(crate::gen::RelicId),
    Potion(crate::gen::PotionId),
    Gold(i32),
    RemoveCard,
    Linked,
    CardRewardAlt(crate::run::types::CardRewardAlt),
    /// A shop entry with its current price.
    ShopEntry { entry: crate::run::shop::ShopEntryInfo, cost: i32, affordable: bool },
    RestOption(crate::run::rest::RestOption),
    /// An event option: its localization key, whether it is locked, and the relic it grants if any.
    EventOption { key: String, locked: bool, relic: Option<crate::gen::RelicId> },
    Text(String),
    /// A cell of a grid screen (the Crystal Sphere's fogged cells), by column and row.
    Cell { x: u8, y: u8 },
}

/// Which prompt text a selection shows (`CardSelectorPrefs.*SelectionPrompt` or a model's own).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Prompt {
    None,
    Exhaust,
    Discard,
    Upgrade,
    Transform,
    Remove,
    Enchant,
    /// The source model's `selectionScreenPrompt`.
    Source,
}

/// A pending player decision raised from inside effect code.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct ChoiceRequest {
    pub kind: SelectKind,
    /// The option list. For card selections each entry is a card; other kinds use `labels`.
    pub cards: Vec<CardUid>,
    /// Number of options when `cards` is not used.
    pub option_count: u16,
    pub min: u16,
    pub max: u16,
    /// Whether the selection may be declined entirely (`canSkip` / `Cancelable`).
    pub can_skip: bool,
    /// The model that asked.
    pub source: Option<ModelRef>,
    pub prompt: Prompt,
    /// Pile the options come from (for `CombatPile`).
    pub pile: PileType,
    /// For bundle choices: the size of each bundle, partitioning `cards`.
    pub groups: Vec<u16>,
    /// Non-card options (rewards, shop entries, event options); empty for card selections.
    pub items: Vec<ChoiceItem>,
    /// Localization key of the page text shown with the choice (events).
    pub page: Option<String>,
}

/// The player's reply: indices into the request's option list, in selection order.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Answer {
    pub picks: Vec<u16>,
    /// Hash of the request this answers, checked on replay.
    pub fingerprint: u64,
    /// Not an answer but a potion-belt action taken while the request was on screen; the same
    /// request is asked again afterwards.
    pub belt: Option<BeltAction>,
}

/// Using the potion belt while a room screen (rewards, shop, rest site, treasure, event) is open.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum BeltAction {
    Use { slot: u8, target: Option<CreatureId> },
    Discard { slot: u8 },
}

impl SelectKind {
    /// Screens on which the potion belt stays usable.
    pub fn is_room_screen(self) -> bool {
        matches!(self, SelectKind::Rewards | SelectKind::CardReward | SelectKind::Shop | SelectKind::RestSite | SelectKind::Treasure | SelectKind::Event)
    }
    /// A selection overlay (deck card picks for smithing, removal, transformation, relic and event
    /// effects, ...) as opposed to a room screen. Outside combat the belt stays usable while one
    /// is open: `NPotionPopup.RefreshButtons` enables Use for an `AnyTime` potion and Discard for
    /// any potion regardless of `InACardSelectScreen`, and both run as `NonCombat` actions.
    /// `DiscardPotion` is this engine's own prompt for the belt and is not one of them.
    pub fn is_selection_overlay(self) -> bool {
        !self.is_room_screen() && self != SelectKind::DiscardPotion
    }
}

/// Structured log of what happened, for agents (reward shaping), debugging and the TUI.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum LogEvent {
    CardPlayed { card: CardUid, id: crate::gen::CardId, target: Option<CreatureId> },
    CardDrawn { card: CardUid },
    CardMoved { card: CardUid, from: PileType, to: PileType },
    Shuffled,
    Damage { target: CreatureId, blocked: i32, unblocked: i32, killed: bool, dealer: Option<CreatureId> },
    BlockGained { target: CreatureId, amount: i32 },
    Healed { target: CreatureId, amount: i32 },
    PowerChanged { target: CreatureId, power: crate::gen::PowerId, amount: i32, total: i32 },
    PowerRemoved { target: CreatureId, power: crate::gen::PowerId },
    CreatureDied { creature: CreatureId },
    /// `monster` is display data: the log outlives the creature it names.
    CreatureAdded { creature: CreatureId, monster: Option<crate::gen::MonsterId> },
    MonsterMove { creature: CreatureId, move_idx: u8 },
    EnergyChanged { delta: i32 },
    StarsChanged { delta: i32 },
    GoldChanged { delta: i32 },
    TurnStarted { side: CombatSide, round: i32 },
    CombatStarted,
    CombatEnded { victory: bool },
    PotionUsed { potion: crate::gen::PotionId },
    RelicObtained { relic: crate::gen::RelicId },
    Text(String),
    /// Display only: an orb was channeled / evoked.
    OrbChanneled { orb: crate::gen::OrbId },
    OrbEvoked { orb: crate::gen::OrbId },
}

/// Stages of a root that are run early when a choice pauses a hook-context flow
/// (mirrors the live game, where the turn flow continues while the choice is open).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Deferred {
    /// `Hook.AfterSideTurnStart` + orb turn-start triggers + win check, normally run after `SetupPlayerTurn`.
    /// Carries `creaturesStartingTurn`, the list `StartTurn` captured at its top.
    RestOfStartTurn(Vec<CreatureId>),
}

/// Transient per-root execution state (not part of the snapshot).
#[derive(Default)]
pub struct Exec {
    pub answers: Vec<Answer>,
    pub cursor: usize,
    pub request: Option<ChoiceRequest>,
    pub on_pause: Option<Deferred>,
    /// Set once a deferred stage has been run so the outer flow skips it.
    pub deferred_done: bool,
    pub log: Vec<LogEvent>,
    /// Log entries to drop because they were already delivered before a replay.
    pub log_skip: usize,
    pub log_enabled: bool,
    /// An orb that left the queue while the turn-start / turn-end orb loop still holds it
    /// (`OrbQueue.BeforeTurnEnd` iterates `Orbs.ToList()`): set only while its triggers run.
    pub detached_orb: Option<OrbInst>,
    /// `RunManager.EnterAct(0)` is entering the starting room: `Hook.AfterActEntered` is due as
    /// soon as that room has been entered (for Neow: before the first option is picked).
    pub act_entered_pending: bool,
}

pub struct Cx<'a> {
    pub g: &'a mut Game,
    pub x: &'a mut Exec,
}

impl Deref for Cx<'_> {
    type Target = Game;
    #[inline]
    fn deref(&self) -> &Game {
        self.g
    }
}
impl DerefMut for Cx<'_> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Game {
        self.g
    }
}

pub fn fingerprint(req: &ChoiceRequest) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    req.hash(&mut h);
    h.finish()
}

impl<'a> Cx<'a> {
    pub fn new(g: &'a mut Game, x: &'a mut Exec) -> Cx<'a> {
        // A root begins: no listener snapshot is alive, so the slot-reuse log can start over.
        g.reused_cards.0.clear();
        Cx { g, x }
    }

    /// Reborrow for passing down while keeping `self` usable afterwards.
    #[inline]
    pub fn rb(&mut self) -> Cx<'_> {
        Cx { g: self.g, x: self.x }
    }

    #[inline]
    pub fn log(&mut self, ev: LogEvent) {
        if self.x.log_enabled {
            if self.x.log_skip > 0 {
                self.x.log_skip -= 1;
            } else {
                self.x.log.push(ev);
            }
        }
    }

    /// Asks the player to pick between `min` and `max` of the request's options.
    /// Returns the picked indices. Auto-resolution rules (no decision when there is
    /// nothing to decide) are the caller's responsibility, as in `CardSelectCmd`.
    pub fn choose(&mut self, req: ChoiceRequest) -> R<Vec<u16>> {
        if let Some(d) = self.x.on_pause.take() {
            crate::combat::run_deferred(self, d)?;
            self.x.deferred_done = true;
            // The turn flow ran ahead of this choice; if it ended the combat there is nothing to choose.
            if crate::dispatch::is_over_or_ending(self.g) {
                return Ok(Vec::new());
            }
        }
        let mut req = req;
        while self.x.cursor < self.x.answers.len() {
            let a = self.x.answers[self.x.cursor].clone();
            self.x.cursor += 1;
            let Some(belt) = a.belt else {
                debug_assert_eq!(a.fingerprint, fingerprint(&req), "replay diverged at choice {}: {:?}", self.x.cursor - 1, req);
                return Ok(a.picks);
            };
            // A belt action taken while this screen was open: do it, then ask again.
            let was_combat = self.g.run.as_deref().is_some_and(|r| r.phase == crate::run::types::Phase::Combat);
            match belt {
                BeltAction::Use { slot, target } => crate::potion::use_potion_action(self, slot, target)?,
                BeltAction::Discard { slot } => crate::potion::discard(self, slot)?,
            }
            let now_combat = self.g.run.as_deref().is_some_and(|r| r.phase == crate::run::types::Phase::Combat);
            if (now_combat && !was_combat) || self.is_dead(CreatureId::PLAYER) {
                // The potion changed the room (a fight started) or killed the player: this screen is gone.
                return Err(Interrupt::Abort);
            }
            // The request was built before the potion took effect; refresh what the potion can change.
            let gold = self.player.gold;
            for item in req.items.iter_mut() {
                if let ChoiceItem::ShopEntry { cost, affordable, .. } = item {
                    *affordable = *cost <= gold;
                }
            }
        }
        self.x.request = Some(req);
        Err(Interrupt::Suspend)
    }
}
