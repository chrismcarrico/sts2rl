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
    /// A listener of a parkable hook asked for a choice during a player action: the listener stops
    /// here and is continued after the action (see [`Parking`]). Caught by its dispatcher.
    Park,
    /// A parked listener has been continued to its end; unwind to the root.
    Resumed,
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
    /// A shop entry with its current price; `affordable` is whether it can be bought now (the gold,
    /// and for a potion a free belt slot).
    ShopEntry { entry: crate::run::shop::ShopEntryInfo, cost: i32, affordable: bool },
    RestOption(crate::run::rest::RestOption),
    /// An event option: its localization key, whether it is locked, the relic it grants if any, and
    /// the text variables of this option alone (display data, see [`OptionText`]).
    EventOption { key: String, locked: bool, relic: Option<crate::gen::RelicId>, text: OptionText },
    Text(String),
    /// A cell of a grid screen (the Crystal Sphere's fogged cells), by column and row.
    Cell { x: u8, y: u8 },
}

/// The value of a text variable: a number, or text. Text is plain (English) or `@<table>:<key>`
/// naming a localization entry, like an event's string vars (`event::set_str_var`).
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum VarValue {
    Num(crate::dotnet::Dec),
    Str(String),
}

impl From<crate::dotnet::Dec> for VarValue {
    fn from(v: crate::dotnet::Dec) -> VarValue {
        VarValue::Num(v)
    }
}
impl From<i32> for VarValue {
    fn from(v: i32) -> VarValue {
        VarValue::Num(crate::dotnet::Dec::from_i32(v))
    }
}
impl From<&str> for VarValue {
    fn from(v: &str) -> VarValue {
        VarValue::Str(v.to_string())
    }
}
impl From<String> for VarValue {
    fn from(v: String) -> VarValue {
        VarValue::Str(v)
    }
}

/// What one event option adds to its own texts (`LocString.Add` on the option's title and
/// description, which the C# builds per option). Display only: never read by game logic.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct OptionText {
    /// Variables of the option's `.title` entry.
    pub title_vars: Vec<(String, VarValue)>,
    /// Variables of the option's `.description` entry.
    pub description_vars: Vec<(String, VarValue)>,
    /// Slot contents of the option's relic when the event configured the instance before offering
    /// it (`SetupForPlayer`), so its description can show them.
    pub relic_state: Option<[i32; 6]>,
}

/// What lies on an uncovered cell of a [`Board`] (the Crystal Sphere's `CrystalSphereItem`s).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum BoardItem {
    Relic,
    RarePotion,
    Potion,
    RareCardReward,
    UncommonCardReward,
    CommonCardReward,
    Curse,
    BigGold,
    Gold,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum BoardCell {
    /// Still fogged (and offered as a `ChoiceItem::Cell`).
    Hidden,
    /// Uncovered, nothing there.
    Empty,
    /// Uncovered, part of an item.
    Item(BoardItem),
}

/// The tool a click on a [`Board`] cell uses (`CrystalSphereMinigame.CrystalSphereToolType`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum BoardTool {
    /// Uncovers the clicked cell.
    Small,
    /// Uncovers the clicked cell and the eight around it.
    Big,
}

/// A grid screen shown with a choice (the Crystal Sphere minigame). Display data.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Board {
    pub width: u8,
    pub height: u8,
    /// Row-major: the cell at column `x`, row `y` is `cells[y * width + x]`.
    pub cells: Vec<BoardCell>,
    /// Clicks left (`DivinationCount`).
    pub divinations_left: i32,
    pub tool: BoardTool,
}

impl Board {
    pub fn cell(&self, x: usize, y: usize) -> Option<BoardCell> {
        (x < self.width as usize && y < self.height as usize).then(|| self.cells.get(y * self.width as usize + x).copied()).flatten()
    }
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
    /// The player who answers.
    pub player: PlayerId,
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
    /// The grid a grid screen shows (the Crystal Sphere).
    pub board: Option<Box<Board>>,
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
    /// Not a belt action: a tool's state edit made while the request was on screen (`Sim::debug_*`).
    Debug(DebugEdit),
}

/// A direct state edit for tests and tools (`Sim::debug_add_gold`, `Sim::debug_give_potion`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum DebugEdit {
    AddGold(i32),
    GivePotion(crate::gen::PotionId),
}

impl DebugEdit {
    pub fn apply(self, g: &mut Game) {
        match self {
            DebugEdit::AddGold(n) => g.players[0].gold = (g.players[0].gold + n).max(0),
            DebugEdit::GivePotion(id) => {
                crate::api::add_potion_silently(g, PlayerId::P0, id);
            }
        }
    }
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

/// The model whose code was running when a log entry was made (a card being played, a relic's or
/// power's listener, a potion, a monster's move, an orb), named by id so it outlives the model.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Cause {
    Card { card: CardUid, id: crate::gen::CardId },
    Relic { owner: PlayerId, id: crate::gen::RelicId },
    /// `applier`: who applied it (the player whose poison is ticking on an enemy).
    Power { owner: CreatureId, id: crate::gen::PowerId, applier: Option<CreatureId> },
    Potion { owner: PlayerId, id: crate::gen::PotionId },
    Orb { owner: PlayerId, id: crate::gen::OrbId },
    Monster { creature: CreatureId, id: crate::gen::MonsterId },
    Enchantment { card: CardUid, id: crate::gen::EnchantmentId },
    Affliction { card: CardUid, id: crate::gen::AfflictionId },
}

/// Attribution of one log entry (see [`crate::api::Sim::drain_log`]). Not part of the game state.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct LogMeta {
    /// The innermost running model, if any.
    pub cause: Option<Cause>,
    /// Which call of that model (numbered within the step): entries with the same `call` come
    /// from one trigger.
    pub call: u32,
    /// The models that changed the amount (damage and block entries).
    pub modifiers: Vec<Cause>,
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
    /// `monster` and `move_id` (the move's state id in its graph, `"STUNNED"` for a stun) are display
    /// data: the log outlives the creature.
    MonsterMove { creature: CreatureId, move_idx: u8, monster: crate::gen::MonsterId, move_id: std::borrow::Cow<'static, str> },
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
    /// Display only: a creature's maximum HP changed by `delta`.
    MaxHpChanged { target: CreatureId, delta: i32 },
    /// Display only: how many cards a player's turn-start draw is, logged (with what changed it)
    /// when something changed it.
    HandDraw { player: PlayerId, count: i32 },
}

/// Stages of a root that are run early when a choice pauses a hook-context flow
/// (mirrors the live game, where the turn flow continues while the choice is open).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Deferred {
    /// `Hook.AfterSideTurnStart` + orb turn-start triggers + win check, normally run after `SetupPlayerTurn`.
    /// Carries `creaturesStartingTurn`, the list `StartTurn` captured at its top, and the first
    /// player whose `SetupPlayerTurn` had not begun (those run first).
    RestOfStartTurn(Vec<CreatureId>, u8),
    /// The listeners of `Hook.BeforeFlush` / `BeforeTurnEnd` / `AfterTurnEnd` that follow the one
    /// now running, up to the dispatcher's `Task.WhenAll` (the innermost `Exec::joined` frame).
    RestOfHook,
}

/// One step of a resume script: when the parkable listener call number `ord` asks for its choice,
/// the game is replaced by `state` (what the rest of the action left behind) and answers continue
/// from `cursor`.
#[derive(Clone)]
pub struct ParkStep {
    pub ord: u32,
    pub state: Box<Game>,
    pub cursor: usize,
}

/// One running call of a listener of a parkable hook.
struct ParkFrame {
    ord: u32,
    /// Its choices are asked in place (it has been continued, as the original's hook action).
    live: bool,
}

/// `HookPlayerChoiceContext` for `Hook.AfterDeath`, `AfterDiedToDoom` and `BeforeSideTurnStart`: the
/// dispatcher does not wait for a listener that asks for a choice. During a card play or potion use
/// the listener is parked (a hook action is queued behind the running action), the action carries on,
/// and the listener continues from its choice afterwards; if the combat ended meanwhile it never does.
/// The same holds from `Hook.BeforeCombatStart` to the first play phase of a combat, while the
/// action executor is paused (`combat::first_turn`).
///
/// Without coroutines this is done by re-execution: the first pass stops the listener at its choice
/// (`Interrupt::Park`, its effects so far stay) and finishes the action. A second pass re-runs the
/// root from its snapshot up to the same choice, swaps in the state the first pass ended with, and
/// lets the listener run on from there; when it returns, `Interrupt::Resumed` unwinds the rest.
#[derive(Default)]
pub struct Parking {
    pub enabled: bool,
    /// What `enabled` is when a pass begins: the root is a player action.
    pub action: bool,
    /// The root can continue parked listeners once it is over (`Sim::execute`), so the window in
    /// which a combat start keeps the action executor paused may park them too.
    pub resumable: bool,
    seq: u32,
    frames: Vec<ParkFrame>,
    pub script: Vec<ParkStep>,
    pub script_pos: usize,
    /// Listener calls parked in this pass, after its script was used up.
    pub parked: Vec<u32>,
    /// The game at the moment the continued listener returned.
    pub finished: Option<Box<Game>>,
}

impl Parking {
    /// Prepares a pass that follows `script`.
    pub fn start_pass(&mut self, script: Vec<ParkStep>) {
        self.enabled = self.action;
        self.seq = 0;
        self.frames.clear();
        self.script = script;
        self.script_pos = 0;
        self.parked.clear();
        self.finished = None;
    }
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
    /// The running passes of the dispatchers that join their listeners (`dispatch::JoinFrame`).
    pub joined: Vec<crate::dispatch::JoinFrame>,
    pub log: Vec<LogEvent>,
    /// One per `log` entry.
    pub log_meta: Vec<LogMeta>,
    /// The models running, innermost last, with their call numbers (only while logging).
    pub causes: Vec<(Cause, u32)>,
    pub cause_calls: u32,
    /// Log entries to drop because they were already delivered before a replay.
    pub log_skip: usize,
    pub log_enabled: bool,
    /// The pass is re-running a prefix whose log was already produced.
    pub log_muted: bool,
    pub parking: Parking,
    /// The root's snapshot was taken without the combat history (the largest part of a long
    /// fight's state, and append-only): the lengths the history had at that moment. The snapshot
    /// is completed from the live history only if it turns out to be needed.
    pub hist_base: Option<(usize, usize)>,
    /// That part of the history, saved because the live one was about to be discarded.
    pub hist_prefix: Option<History>,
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
        self.log_with(ev, &[], None)
    }

    /// Logs `ev` with the models that modified its amount, and `fallback` as its cause when no
    /// model is running (damage from a card with nothing on the cause stack).
    pub fn log_with(&mut self, ev: LogEvent, modifiers: &[ModelRef], fallback: Option<ModelRef>) {
        if self.x.log_enabled && !self.x.log_muted {
            if self.x.log_skip > 0 {
                self.x.log_skip -= 1;
            } else {
                let (cause, call) = match self.x.causes.last() {
                    Some(&(c, n)) => (Some(c), n),
                    None => (fallback.and_then(|m| self.cause_of(m)), 0),
                };
                let modifiers = modifiers.iter().filter_map(|&m| self.cause_of(m)).collect();
                self.x.log.push(ev);
                self.x.log_meta.push(LogMeta { cause, call, modifiers });
            }
        }
    }

    /// `m` named by id (`None` if it is gone).
    pub fn cause_of(&self, m: ModelRef) -> Option<Cause> {
        let g = &*self.g;
        Some(match m {
            ModelRef::Power(p) => {
                let inst = g.combat.as_deref()?.powers.get(p.uid.idx())?;
                Cause::Power { owner: p.owner, id: inst.id, applier: inst.applier }
            }
            ModelRef::Monster(c) => Cause::Monster { creature: c, id: g.creatures.get(c.idx())?.monster.as_ref()?.id },
            ModelRef::Relic(r) => Cause::Relic { owner: r.owner(), id: g.relic(r)?.id },
            ModelRef::Potion(p) => Cause::Potion { owner: p.owner(), id: g.potion_inst(p)?.id },
            ModelRef::Orb(o) => Cause::Orb { owner: o.owner(), id: g.orb_inst(o)?.id },
            ModelRef::Card(c) => Cause::Card { card: c, id: g.cards.get(c.idx())?.id },
            ModelRef::Affliction(c) => Cause::Affliction { card: c, id: g.cards.get(c.idx())?.afflict.as_ref()?.id },
            ModelRef::Enchantment(c) => Cause::Enchantment { card: c, id: g.cards.get(c.idx())?.enchant.as_ref()?.id },
        })
    }

    /// Model `m` starts running (a listener call, a card play, ...): what it logs is attributed to
    /// it until [`Cx::cause_leave`]. Returns whether anything was pushed (only while logging).
    #[inline]
    pub fn cause_enter(&mut self, m: ModelRef) -> bool {
        if !self.x.log_enabled {
            return false;
        }
        match self.cause_of(m) {
            Some(c) => self.cause_push(c),
            None => false,
        }
    }

    /// [`Cx::cause_enter`] for a model already named (an orb that has left its queue).
    #[inline]
    pub fn cause_push(&mut self, c: Cause) -> bool {
        if !self.x.log_enabled {
            return false;
        }
        self.x.cause_calls += 1;
        let n = self.x.cause_calls;
        self.x.causes.push((c, n));
        true
    }

    #[inline]
    pub fn cause_leave(&mut self, entered: bool) {
        if entered {
            self.x.causes.pop();
        }
    }

    /// Enters a call of a listener of a parkable hook (only while parking is enabled).
    #[inline]
    pub fn park_enter(&mut self) {
        let pk = &mut self.x.parking;
        let ord = pk.seq;
        pk.seq += 1;
        pk.frames.push(ParkFrame { ord, live: false });
    }

    /// Leaves that call with its result `r`: a parked listener counts as done for its dispatcher,
    /// and the return of the continued one ends the pass.
    pub fn park_leave(&mut self, r: R) -> R {
        let frame = self.x.parking.frames.pop().expect("park frame");
        match r {
            Err(Interrupt::Park) => Ok(()),
            Ok(()) if frame.live => {
                let pk = &mut self.x.parking;
                debug_assert_eq!(pk.script_pos, pk.script.len(), "a continued listener returned before the pass reached its target");
                if pk.finished.is_none() {
                    pk.finished = Some(Box::new(self.g.clone()));
                    // Whatever the unwinding still does is not part of the game.
                    self.x.log_muted = true;
                }
                Err(Interrupt::Resumed)
            }
            r => r,
        }
    }

    /// `PlayerChoiceContext.SignalPlayerChoiceBegun`: the point at which a listener of a parkable
    /// hook stops until the running action is over. A selection that shows live state (a pile, the
    /// hand) calls this before reading it; `choose` calls it in any case.
    pub fn begin_choice(&mut self) -> R {
        let pk = &mut self.x.parking;
        if !pk.enabled {
            return Ok(());
        }
        let Some(top) = pk.frames.last_mut() else { return Ok(()) };
        if top.live {
            return Ok(());
        }
        if let Some(step) = pk.script.get(pk.script_pos) {
            if step.ord == top.ord {
                self.g.clone_from(&step.state);
                self.x.cursor = step.cursor;
                top.live = true;
                pk.script_pos += 1;
                if pk.script_pos == pk.script.len() {
                    self.x.log_muted = false;
                }
                return Ok(());
            }
        } else {
            pk.parked.push(top.ord);
        }
        Err(Interrupt::Park)
    }

    /// Asks the player to pick between `min` and `max` of the request's options.
    /// Returns the picked indices. Auto-resolution rules (no decision when there is
    /// nothing to decide) are the caller's responsibility, as in `CardSelectCmd`.
    pub fn choose(&mut self, req: ChoiceRequest) -> R<Vec<u16>> {
        self.begin_choice()?;
        if let Some(d) = self.x.on_pause.take() {
            crate::combat::run_deferred(self, d)?;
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
            // The belt is the chooser's.
            let who = req.player;
            let was_combat = self.g.run.as_deref().is_some_and(|r| r.phase == crate::run::types::Phase::Combat);
            let was_alive = self.is_alive(who.creature());
            match belt {
                BeltAction::Use { slot, target } => crate::potion::use_potion_action(self, who, slot, target)?,
                BeltAction::Discard { slot } => crate::potion::discard(self, who, slot)?,
                BeltAction::Debug(edit) => edit.apply(self.g),
            }
            let now_combat = self.g.run.as_deref().is_some_and(|r| r.phase == crate::run::types::Phase::Combat);
            if (now_combat && !was_combat) || (was_alive && self.is_dead(who.creature())) {
                // The potion changed the room (a fight started) or killed the player: this screen is gone.
                return Err(Interrupt::Abort);
            }
            // The request was built before the potion took effect; refresh what the potion can change.
            for item in req.items.iter_mut() {
                if let ChoiceItem::ShopEntry { entry, cost, affordable } = item {
                    *affordable = crate::run::shop::can_buy(self.g, who, entry, *cost);
                }
            }
        }
        self.x.request = Some(req);
        Err(Interrupt::Suspend)
    }
}
