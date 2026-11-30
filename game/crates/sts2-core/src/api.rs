//! The public simulation API: construct a game, list legal actions, step.
//!
//! Every decision the game can ask for, including choices raised in the middle of an
//! effect, is one [`Action`] taken from [`Sim::legal_actions`].

use serde::{Deserialize, Serialize};

use crate::card;
use crate::combat::{self, CombatSetup};
use crate::dispatch as hook;
use crate::dotnet::hash::{canonicalize_seed, seed_from_string};
use crate::dotnet::Rng;
use crate::exec::*;
use crate::gen::*;
use crate::registry::Spawn;
use crate::run;
use crate::state::*;
use crate::types::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Action {
    /// Play the card at `hand` (index into the hand) at `target`.
    PlayCard { hand: u8, target: Option<CreatureId> },
    UsePotion { slot: u8, target: Option<CreatureId> },
    DiscardPotion { slot: u8 },
    EndTurn,
    /// Toggle-on option `idx` of the pending selection.
    Select { idx: u16 },
    /// Finish a selection that allows a variable number of picks.
    Confirm,
    /// Decline a skippable choice (also: leave the shop, proceed from rewards).
    Skip,
    /// Travel to a map point.
    Travel { col: i8, row: i8 },
    /// Undo one pick of a multi-pick selection that has not been confirmed yet.
    Deselect { idx: u16 },
}

/// The decision context the game is waiting in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Context {
    /// Player's turn in combat.
    CombatPlay,
    /// A mid-effect selection (see [`Sim::pending_choice`]).
    Choice(SelectKind),
    /// Combat is over (sandbox) and nothing further can be done.
    CombatOver { victory: bool },
    /// The run has ended.
    GameOver,
    /// On the map, choosing the next point.
    Map,
    /// The run is over.
    RunOver { victory: bool },
}

/// A re-runnable top-level operation. When a choice suspends it, the engine restores the
/// snapshot taken before it started and runs it again with the recorded answers.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Root {
    StartCombat(SandboxCombat),
    /// The card's owner plays it.
    PlayCard { card: CardUid, target: Option<CreatureId> },
    UsePotion { player: PlayerId, slot: u8, target: Option<CreatureId> },
    /// `player` is ready to end the turn (it ends once every living player is).
    EndTurn { player: PlayerId },
    StartRun,
    Travel(crate::map::MapCoord),
    /// Enter an event room directly (tests and tools).
    DebugEvent(EventId),
    /// Enters the first room of the run (continues `StartRun`).
    ActStartRoom,
    /// Offers a custom rewards screen (tests and tools).
    DebugRewards(Vec<run::types::Reward>),
    /// Runs `combat::first_turn` again on the current combat (tests).
    DebugFirstTurn,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum SandboxCombat {
    Encounter(EncounterId),
    Monsters(Vec<MonsterId>),
    /// Monsters placed in the slots of `layout`, for those whose moves depend on their slot
    /// (`Exoskeleton`, `Myte`). The encounter itself (its rewards, its own setup) is not used.
    Spawns { layout: EncounterId, spawns: Vec<SandboxSpawn> },
}

/// One monster of [`SandboxCombat::Spawns`].
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SandboxSpawn {
    pub monster: MonsterId,
    /// Index into the layout encounter's `Slots`.
    pub slot: Option<u8>,
    /// Initial values for `MonsterInst::state`, as an encounter would set them.
    pub setup: [i32; 2],
}

impl SandboxSpawn {
    pub fn at(monster: MonsterId, slot: u8) -> SandboxSpawn {
        SandboxSpawn { monster, slot: Some(slot), setup: [0; 2] }
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Pending {
    /// State before the root began.
    pub base: Game,
    pub root: Root,
    pub answers: Vec<Answer>,
    pub request: ChoiceRequest,
    /// Picks made so far for `request`.
    pub partial: Vec<u16>,
    /// Log entries already delivered to the caller for this root.
    pub delivered: usize,
}

/// Starting configuration for a sandbox game (no run layer).
#[derive(Clone, Debug)]
pub struct SandboxSpec {
    pub seed: String,
    pub character: CharacterId,
    pub ascension: u8,
    /// `None` uses the character's starting deck.
    pub deck: Option<Vec<(CardId, u8)>>,
    /// `None` uses the character's starting relics.
    pub relics: Option<Vec<RelicId>>,
    pub potions: Vec<PotionId>,
    pub hp: Option<i32>,
    pub max_hp: Option<i32>,
    pub gold: Option<i32>,
    pub act_index: i32,
    pub total_floor: i32,
}

impl SandboxSpec {
    pub fn new(seed: &str, character: CharacterId) -> SandboxSpec {
        SandboxSpec {
            seed: seed.to_string(),
            character,
            ascension: 0,
            deck: None,
            relics: None,
            potions: Vec::new(),
            hp: None,
            max_hp: None,
            gold: None,
            act_index: 0,
            total_floor: 1,
        }
    }
}

const SAVE_MAGIC: [u8; 4] = *b"STS2";
/// Bump whenever `Game`, `Pending` or anything they contain changes shape.
const SAVE_VERSION: u32 = 6;

#[derive(Serialize)]
struct SaveRef<'a> {
    g: &'a Game,
    pending: &'a Option<Box<Pending>>,
    log: &'a Vec<LogEvent>,
    log_enabled: bool,
}
#[derive(Deserialize)]
struct SaveOwned {
    g: Game,
    pending: Option<Box<Pending>>,
    log: Vec<LogEvent>,
    log_enabled: bool,
}

/// A game plus the transient machinery around it (pending choice, scratch snapshot, log).
#[derive(Clone)]
pub struct Sim {
    pub g: Game,
    pub pending: Option<Box<Pending>>,
    log: Vec<LogEvent>,
    /// Attribution of each `log` entry (not saved: entries restored from a save have none).
    log_meta: Vec<crate::exec::LogMeta>,
    pub log_enabled: bool,
    /// Check mode (fuzzing): every completed root that involved choices is executed a second time
    /// from its snapshot, with logging off, and must reproduce the same state.
    pub verify_replay: bool,
    scratch: Option<Box<Game>>,
    legal: Vec<Action>,
    legal_valid: bool,
    /// The player `legal` was computed for.
    legal_for: PlayerId,
}

/// `new Player(...)` + `RunRngSet` + `PlayerRngSet` for a fresh game.
pub fn new_game(seed: &str, character: CharacterId, ascension: u8) -> Game {
    new_coop_game(seed, &[character], ascension)
}

fn new_player(k: usize, seed: u32, character: CharacterId) -> (Player, Creature) {
    let ch = character.def();
    let id = PlayerId(k as u8);
    // PlayerRngSet seed = hash(seed) + slotIndex.
    let rngs: [Rng; 3] = std::array::from_fn(|i| Rng::named(seed.wrapping_add(k as u32), PSTREAM_NAMES[i]));
    let player = Player {
        id,
        rngs,
        character,
        gold: ch.gold,
        max_energy: ch.max_energy,
        base_orb_slots: ch.orb_slots,
        relics: Vec::new(),
        potions: vec![None; 3],
        deck: Vec::new(),
        active_for_hooks: true,
        can_remove_potions: true,
        card_rarity_offset: (-0.05f32).to_bits(),
        potion_odds: 0.4f32.to_bits(),
        relic_bag: Default::default(),
        card_shop_removals_used: 0,
    };
    let creature = Creature {
        block: 0,
        hp: ch.hp,
        max_hp: ch.hp,
        side: CombatSide::Player,
        in_combat: false,
        combat_id: k as u32,
        slot: -1,
        monster: None,
        is_player: true,
        player: Some(id),
        is_pet: false,
        pet_owner: None,
        powers: Default::default(),
        monster_max_hp_before_modification: 0,
        hp_display: HpDisplay::Normal,
    };
    (player, creature)
}

/// A game with one player per character, in slot order (player `k` is creature `k`).
pub fn new_coop_game(seed: &str, characters: &[CharacterId], ascension: u8) -> Game {
    assert!(!characters.is_empty() && characters.len() <= MAX_PLAYERS, "1 to {MAX_PLAYERS} players");
    let seed_string = canonicalize_seed(seed);
    let seed = seed_from_string(&seed_string);
    let rngs: [Rng; 12] = std::array::from_fn(|i| Rng::named(seed, STREAM_NAMES[i]));
    let (players, creatures): (Vec<Player>, Vec<Creature>) = characters.iter().enumerate().map(|(k, &c)| new_player(k, seed, c)).unzip();
    Game {
        seed_string,
        seed,
        ascension,
        rngs,
        players,
        next_relic_uid: 0,
        next_potion_uid: 0,
        creatures,
        cards: Vec::new(),
        card_hooks: Default::default(),
        other_hooks: Default::default(),
        free_cards: Vec::new(),
        reused_cards: Default::default(),
        combat: None,
        act_index: 0,
        total_floor: 0,
        lost: false,
        removed_relic: None,
        run: None,
    }
}

/// `Player.AddRelicInternal` without pickup effects.
pub fn add_relic_silently(g: &mut Game, p: PlayerId, id: RelicId) -> RelicRef {
    let uid = RelicRef::new(p, g.next_relic_uid);
    g.next_relic_uid += 1;
    crate::coverage::hit(crate::coverage::Kind::Relic, id as usize);
    g.note_listener(crate::registry::reg().relic_masks[id as usize]);
    let floor_added = g.total_floor;
    g.player_mut(p).relics.push(RelicInst { id, uid, is_wax: false, is_melted: false, stack_count: 1, floor_added, state: [0; 6] });
    uid
}

/// `Player.AddPotionInternal`: returns false when there is no free slot.
pub fn add_potion_silently(g: &mut Game, p: PlayerId, id: PotionId) -> bool {
    let Some(i) = g.player(p).potions.iter().position(|s| s.is_none()) else { return false };
    let uid = PotionRef::new(p, g.next_potion_uid);
    g.next_potion_uid += 1;
    g.note_listener(crate::registry::reg().potion_masks[id as usize]);
    g.player_mut(p).potions[i] = Some(PotionInst { id, uid, queued: false });
    true
}

impl Sim {
    fn from_game(g: Game) -> Sim {
        Sim { g, pending: None, log: Vec::new(), log_meta: Vec::new(), log_enabled: true, verify_replay: false, scratch: None, legal: Vec::new(), legal_valid: false, legal_for: PlayerId::P0 }
    }

    /// A game outside of any run: a character with a deck, relics and potions, ready to fight.
    pub fn sandbox(spec: &SandboxSpec) -> Sim {
        Sim::sandbox_coop(std::slice::from_ref(spec))
    }

    /// A sandbox game with one player per spec, in slot order. The seed, ascension, act and floor
    /// are the first spec's.
    pub fn sandbox_coop(specs: &[SandboxSpec]) -> Sim {
        let first = &specs[0];
        let characters: Vec<CharacterId> = specs.iter().map(|s| s.character).collect();
        let mut g = new_coop_game(&first.seed, &characters, first.ascension);
        g.act_index = first.act_index;
        g.total_floor = first.total_floor;
        for (k, spec) in specs.iter().enumerate() {
            let p = PlayerId(k as u8);
            let ch = spec.character.def();
            match &spec.deck {
                Some(d) => {
                    for &(id, upgrades) in d {
                        let c = run::add_starting_card(&mut g, p, id);
                        for _ in 0..upgrades {
                            card::upgrade_internal(&mut g, c);
                        }
                    }
                }
                None => {
                    for &id in ch.deck {
                        run::add_starting_card(&mut g, p, id);
                    }
                }
            }
            for &id in spec.relics.as_deref().unwrap_or(ch.relics) {
                add_relic_silently(&mut g, p, id);
            }
            for &potion in &spec.potions {
                add_potion_silently(&mut g, p, potion);
            }
            let cr = &mut g.creatures[k];
            if let Some(m) = spec.max_hp {
                cr.max_hp = m;
                cr.hp = m;
            }
            if let Some(h) = spec.hp {
                cr.hp = h.min(cr.max_hp);
            }
            if let Some(gold) = spec.gold {
                g.players[k].gold = gold;
            }
        }
        Sim::from_game(g)
    }

    /// A new run: the game stops at its first decision (Neow's options).
    pub fn new_run(seed: &str, character: CharacterId, ascension: u8) -> Sim {
        Sim::new_coop_run(seed, &[character], ascension)
    }

    /// A new co-op run with one player per character, in slot order.
    pub fn new_coop_run(seed: &str, characters: &[CharacterId], ascension: u8) -> Sim {
        let mut sim = Sim::from_game(run::new_coop_run_game(seed, characters, ascension));
        sim.run_root(Root::StartRun);
        sim
    }

    /// Opens a rewards screen with `rewards` (`RewardsCmd.OfferCustom`), as a real root so that its
    /// choices can be answered with `step` (tests and tools).
    pub fn debug_offer_rewards(&mut self, rewards: Vec<run::types::Reward>) {
        assert!(self.pending.is_none(), "a choice is pending");
        self.run_root(Root::DebugRewards(rewards));
    }

    /// Runs the end of a combat start (`Hook.BeforeCombatStart` and the first `StartTurn`) again on
    /// the current combat, so that a test can arrange a state no content reaches by then.
    #[doc(hidden)]
    pub fn debug_first_turn(&mut self) {
        assert!(self.pending.is_none(), "a choice is pending");
        self.run_root(Root::DebugFirstTurn);
    }

    /// Enters `id` as an event room from the map, bypassing the map (tests and tools).
    pub fn debug_enter_event(&mut self, id: EventId) {
        assert!(self.pending.is_none(), "a choice is pending");
        self.run_root(Root::DebugEvent(id));
    }

    /// Sets every player's current and maximum HP, also in the snapshot a pending choice replays
    /// from (tests and tools: lets a weak agent survive deep into a run).
    pub fn debug_set_player_hp(&mut self, hp: i32) {
        self.legal_valid = false;
        for g in [Some(&mut self.g), self.pending.as_mut().map(|p| &mut p.base)].into_iter().flatten() {
            for k in 0..g.players.len() {
                g.creatures[k].max_hp = hp;
                g.creatures[k].hp = hp;
            }
        }
    }

    /// Applies a state edit now (tests and tools). While a choice is pending the edit is recorded
    /// with the answers, like a potion-belt action, and re-applied at this same point whenever the
    /// root replays, so it survives the answer and never alters what happened before it. The screen
    /// is asked again with the request it was built with (shop affordability is refreshed); picks
    /// made so far on it are dropped.
    fn debug_edit(&mut self, edit: crate::exec::DebugEdit) {
        self.legal_valid = false;
        if self.pending.is_some() {
            self.belt_pending(crate::exec::BeltAction::Debug(edit));
        } else {
            edit.apply(&mut self.g);
        }
    }

    /// Adds `amount` gold (negative to take it away; never below zero), also while a choice is
    /// pending (tests and tools).
    pub fn debug_add_gold(&mut self, amount: i32) {
        self.debug_edit(crate::exec::DebugEdit::AddGold(amount));
    }

    /// Puts `id` into the first free potion slot without pickup effects, also while a choice is
    /// pending (tests and tools). Returns false, and does nothing, when the belt is full.
    pub fn debug_give_potion(&mut self, id: PotionId) -> bool {
        if self.g.players[0].potions.iter().all(|p| p.is_some()) {
            return false;
        }
        self.debug_edit(crate::exec::DebugEdit::GivePotion(id));
        true
    }

    // ---- persistence

    /// Serializes the whole simulation (game, pending choice and undelivered log).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = SAVE_MAGIC.to_vec();
        out.extend_from_slice(&SAVE_VERSION.to_le_bytes());
        let body = SaveRef { g: &self.g, pending: &self.pending, log: &self.log, log_enabled: self.log_enabled };
        bincode::serialize_into(&mut out, &body).expect("serialize");
        out
    }

    /// Restores a simulation written by [`Sim::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Sim, String> {
        if bytes.len() < 8 || bytes[..4] != SAVE_MAGIC {
            return Err("not a sts2 save".into());
        }
        let version = u32::from_le_bytes(bytes[4..8].try_into().expect("4 bytes"));
        if version != SAVE_VERSION {
            return Err(format!("unsupported save version {version} (expected {SAVE_VERSION})"));
        }
        let body: SaveOwned = bincode::deserialize(&bytes[8..]).map_err(|e| e.to_string())?;
        let mut sim = Sim::from_game(body.g);
        sim.pending = body.pending;
        sim.log = body.log;
        sim.log_enabled = body.log_enabled;
        Ok(sim)
    }

    pub fn save(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        std::fs::write(path, self.to_bytes())
    }

    pub fn load(path: impl AsRef<std::path::Path>) -> std::io::Result<Sim> {
        let bytes = std::fs::read(path)?;
        Sim::from_bytes(&bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    // ---- observation

    pub fn context(&self) -> Context {
        if let Some(p) = &self.pending {
            return Context::Choice(p.request.kind);
        }
        if let Some(run) = self.g.run.as_deref() {
            match run.phase {
                run::types::Phase::Finished { victory } => return Context::RunOver { victory },
                run::types::Phase::Map => return Context::Map,
                _ => {}
            }
        }
        if self.g.lost {
            return Context::GameOver;
        }
        match self.g.combat.as_deref() {
            Some(c) if c.in_progress && c.phase == TurnPhase::Play => Context::CombatPlay,
            Some(c) if c.ended => Context::CombatOver { victory: c.victory },
            _ => Context::GameOver,
        }
    }

    /// The selection the game is waiting on, with the picks made so far.
    pub fn pending_choice(&self) -> Option<(&ChoiceRequest, &[u16])> {
        self.pending.as_deref().map(|p| (&p.request, p.partial.as_slice()))
    }

    /// Takes the structured log accumulated since the last call.
    pub fn drain_events(&mut self) -> Vec<LogEvent> {
        self.log_meta.clear();
        std::mem::take(&mut self.log)
    }

    /// [`Sim::drain_events`] with each entry's attribution: what caused it and what modified it.
    pub fn drain_log(&mut self) -> Vec<(LogEvent, crate::exec::LogMeta)> {
        let mut meta = std::mem::take(&mut self.log_meta);
        let log = std::mem::take(&mut self.log);
        // Entries restored from a save come first and have no attribution.
        if meta.len() < log.len() {
            let missing = log.len() - meta.len();
            meta.splice(0..0, std::iter::repeat_n(crate::exec::LogMeta::default(), missing));
        }
        log.into_iter().zip(meta).collect()
    }

    /// A hash of the complete game state (including any pending choice).
    pub fn state_hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.g.hash(&mut h);
        self.pending.hash(&mut h);
        h.finish()
    }

    /// The number of players.
    pub fn players(&self) -> usize {
        self.g.players.len()
    }

    /// The players the game is waiting on, in slot order: the chooser of a pending choice; on the
    /// map and in a combat's play phase, every living player who can still act. Empty once
    /// nothing can be done.
    pub fn acting_players(&self) -> Vec<PlayerId> {
        if let Some(p) = &self.pending {
            return vec![p.request.player];
        }
        match self.context() {
            // The living players who have not voted for the next point yet.
            Context::Map => self.g.player_ids().filter(|&p| self.g.is_alive(p.creature()) && !run::has_voted(&self.g, p)).collect(),
            Context::CombatPlay => {
                let c = self.g.combat();
                self.g.player_ids().filter(|&p| self.g.is_alive(p.creature()) && !c.pcs[p.idx()].ready_to_end_turn).collect()
            }
            _ => Vec::new(),
        }
    }

    /// The player [`Sim::legal_actions`] and [`Sim::step`] act for: the first acting player (the
    /// only one in single player).
    pub fn default_actor(&self) -> PlayerId {
        self.acting_players().first().copied().unwrap_or(PlayerId::P0)
    }

    /// The default actor's legal actions.
    pub fn legal_actions(&mut self) -> &[Action] {
        let p = self.default_actor();
        self.legal_actions_for(p)
    }

    /// Player `p`'s legal actions (empty when the game is not waiting on `p`).
    pub fn legal_actions_for(&mut self, p: PlayerId) -> &[Action] {
        if !self.legal_valid || self.legal_for != p {
            self.legal.clear();
            let mut legal = std::mem::take(&mut self.legal);
            self.legal_into(p, &mut legal);
            self.legal = legal;
            self.legal_valid = true;
            self.legal_for = p;
        }
        &self.legal
    }

    /// [`Sim::legal_actions`] for a caller that only has `&Sim` (a renderer): computed afresh
    /// from the current state, without touching the cache.
    pub fn list_legal_actions(&self) -> Vec<Action> {
        self.list_legal_actions_for(self.default_actor())
    }

    /// [`Sim::legal_actions_for`] without touching the cache.
    pub fn list_legal_actions_for(&self, p: PlayerId) -> Vec<Action> {
        let mut out = Vec::new();
        self.legal_into(p, &mut out);
        out
    }

    fn legal_into(&self, who: PlayerId, out: &mut Vec<Action>) {
        if who.idx() >= self.g.players.len() {
            return;
        }
        if let Some(p) = &self.pending {
            if p.request.player != who {
                return;
            }
            let n = p.request.option_count as usize;
            let picked = p.partial.len();
            if picked < p.request.max as usize {
                for i in 0..n as u16 {
                    // Locked event options and shop entries the player cannot afford are listed but
                    // cannot be picked (buying one would do nothing).
                    let locked = match p.request.items.get(i as usize) {
                        Some(crate::exec::ChoiceItem::EventOption { locked: true, .. } | crate::exec::ChoiceItem::ShopEntry { affordable: false, .. }) => true,
                        // A potion reward that can be neither stored nor made room for (a full belt
                        // whose potions cannot be removed) stays on the screen: taking it does nothing.
                        Some(crate::exec::ChoiceItem::Potion(id)) if p.request.kind == SelectKind::Rewards => {
                            let pl = self.g.player(who);
                            let no_room = !pl.potions.iter().any(|s| s.is_none()) && (!pl.can_remove_potions || pl.potions.iter().all(|s| s.is_none()));
                            no_room && hook::should_procure_potion(&self.g, who, *id)
                        }
                        _ => false,
                    };
                    if !p.partial.contains(&i) && !locked {
                        out.push(Action::Select { idx: i });
                    }
                }
            }
            if p.request.min != p.request.max && picked >= p.request.min as usize {
                out.push(Action::Confirm);
            }
            if p.request.can_skip && picked == 0 {
                out.push(Action::Skip);
            }
            // Listed after Confirm/Skip so that "take the first action" policies still terminate.
            for &i in &p.partial {
                out.push(Action::Deselect { idx: i });
            }
            // The potion belt stays usable on room screens.
            if p.request.kind.is_room_screen() && picked == 0 {
                crate::potion::legal_potion_actions(&self.g, who, out);
            } else if p.request.kind.is_selection_overlay() && picked == 0 && !hook::in_progress(&self.g) {
                // ...and, outside combat, under a selection overlay opened from one. A potion that
                // is thrown at something in the room (Foul Potion at the merchant) is left out:
                // its target is behind the overlay.
                let start = out.len();
                crate::potion::legal_potion_actions(&self.g, who, out);
                let g = &self.g;
                let mut i = 0;
                out.retain(|a| {
                    i += 1;
                    let thrown = match a {
                        Action::UsePotion { slot, .. } => {
                            g.player(who).potions[*slot as usize].as_ref().is_some_and(|p| crate::registry::potion_b(p.id).target_type(g, p.id) == TargetType::TargetedNoCreature)
                        }
                        _ => false,
                    };
                    i <= start || !thrown
                });
            }
            return;
        }
        let g = &self.g;
        if let Some(run) = g.run.as_deref() {
            match run.phase {
                run::types::Phase::Finished { .. } => return,
                run::types::Phase::Map => {
                    if g.is_dead(who.creature()) || run::has_voted(g, who) {
                        return;
                    }
                    for c in run::travelable_coords(g) {
                        out.push(Action::Travel { col: c.col as i8, row: c.row as i8 });
                    }
                    // The potion belt works on the map: drink anytime-potions, discard any.
                    crate::potion::legal_potion_actions(g, who, out);
                    return;
                }
                _ => {}
            }
        }
        if g.lost {
            return;
        }
        let Some(c) = g.combat.as_deref() else { return };
        if !c.in_progress || c.phase != TurnPhase::Play {
            return;
        }
        if g.is_dead(who.creature()) || c.pcs[who.idx()].ready_to_end_turn {
            return;
        }
        for (i, &cu) in c.pcs[who.idx()].hand.iter().enumerate() {
            if !card::can_play(g, cu) {
                continue;
            }
            match card::target_type(g, cu) {
                TargetType::AnyEnemy => {
                    for &e in &c.enemies {
                        if card::is_valid_target(g, cu, Some(e)) && g.is_hittable(e) {
                            out.push(Action::PlayCard { hand: i as u8, target: Some(e) });
                        }
                    }
                }
                TargetType::AnyAlly => {
                    for t in card::living_teammates(g, who) {
                        if card::is_valid_target(g, cu, Some(t)) {
                            out.push(Action::PlayCard { hand: i as u8, target: Some(t) });
                        }
                    }
                }
                _ => out.push(Action::PlayCard { hand: i as u8, target: None }),
            }
        }
        crate::potion::legal_potion_actions(g, who, out);
        out.push(Action::EndTurn);
    }

    // ---- stepping

    /// Starts a combat (sandbox).
    pub fn start_combat(&mut self, combat: SandboxCombat) {
        assert!(self.pending.is_none(), "a choice is pending");
        self.run_root(Root::StartCombat(combat));
    }

    /// Applies one action of the default actor. Panics if the action is not legal.
    pub fn step(&mut self, action: Action) {
        let p = self.default_actor();
        self.step_as(p, action)
    }

    /// Applies one action of player `who`. Panics if the action is not legal.
    pub fn step_as(&mut self, who: PlayerId, action: Action) {
        debug_assert!(self.legal_actions_for(who).contains(&action), "illegal action {action:?} for {who:?}");
        self.legal_valid = false;
        match action {
            Action::Select { idx } => {
                let p = self.pending.as_mut().expect("no pending choice");
                p.partial.push(idx);
                let done = p.request.min == p.request.max && p.partial.len() == p.request.max as usize;
                if done {
                    self.answer_pending();
                }
            }
            Action::Confirm => self.answer_pending(),
            Action::Deselect { idx } => {
                let p = self.pending.as_mut().expect("no pending choice");
                p.partial.retain(|i| *i != idx);
            }
            Action::Skip => {
                self.pending.as_mut().expect("no pending choice").partial.clear();
                self.answer_pending();
            }
            Action::PlayCard { hand, target } => {
                let card = self.g.pc(who).hand[hand as usize];
                self.run_root(Root::PlayCard { card, target });
            }
            Action::UsePotion { slot, target } if self.pending.is_some() => self.belt_pending(crate::exec::BeltAction::Use { slot, target }),
            Action::DiscardPotion { slot } if self.pending.is_some() => self.belt_pending(crate::exec::BeltAction::Discard { slot }),
            Action::UsePotion { slot, target } => self.run_root(Root::UsePotion { player: who, slot, target }),
            Action::DiscardPotion { slot } => {
                let mut x = Exec { log_enabled: self.log_enabled, ..Default::default() };
                let mut cx = Cx::new(&mut self.g, &mut x);
                let _ = crate::potion::discard(&mut cx, who, slot);
                self.log.append(&mut x.log);
                self.log_meta.append(&mut x.log_meta);
            }
            Action::EndTurn => self.run_root(Root::EndTurn { player: who }),
            Action::Travel { col, row } => {
                let coord = crate::map::MapCoord { col: col as i32, row: row as i32 };
                if !self.g.is_multiplayer() {
                    self.run_root(Root::Travel(coord));
                } else if let Some(to) = run::vote_travel(&mut self.g, who, coord) {
                    self.run_root(Root::Travel(to));
                }
            }
        }
    }

    /// Runs `root` on a game whose state before the root is `base`.
    fn execute(cx: &mut Cx, root: &Root, base: &mut Game) -> R {
        // A player action is what a parked hook listener waits behind.
        cx.x.parking.action = matches!(root, Root::PlayCard { .. } | Root::UsePotion { .. });
        cx.x.parking.enabled = cx.x.parking.action;
        cx.x.parking.resumable = true;
        let r = Self::execute_root(cx, root);
        let r = Self::resume_parked(cx, root, base, r);
        cx.x.parking.enabled = false;
        cx.x.parking.resumable = false;
        match r {
            Ok(()) | Err(Interrupt::Abort) => {}
            Err(Interrupt::Suspend) => return Err(Interrupt::Suspend),
            Err(Interrupt::Park | Interrupt::Resumed) => unreachable!("parking interrupts stay inside a pass"),
        }
        match combat::end_turn_if_requested(cx) {
            Ok(()) | Err(Interrupt::Abort) => {}
            Err(i) => return Err(i),
        }
        // A combat that just ended continues into its rewards and the rest of the room.
        match run::pump(cx) {
            Ok(()) | Err(Interrupt::Abort) => {
                // An aborted room flow ends the room: a dead player ends the run.
                if cx.in_run() && cx.lost {
                    cx.run_mut().phase = run::types::Phase::Finished { victory: false };
                }
                Ok(())
            }
            Err(i) => Err(i),
        }
    }

    /// Fills in the combat history that the root's snapshot was taken without.
    fn complete_base(cx: &mut Cx, base: &mut Game) {
        let Some((n, m)) = cx.x.hist_base.take() else { return };
        let h = &mut base.combat.as_deref_mut().expect("a snapshot without history has a combat").history;
        match cx.x.hist_prefix.take() {
            Some(prefix) => *h = prefix,
            None => {
                let live = &cx.g.combat.as_deref().expect("the combat whose history the snapshot left out").history;
                h.entries.extend_from_slice(&live.entries[..n]);
                h.attack_results.extend_from_slice(&live.attack_results[..m]);
            }
        }
    }

    /// The original's queued hook actions: continues, one after another, the listeners that were
    /// parked at a choice while the action ran (`exec::Parking`). `r` is the action's own result.
    fn resume_parked(cx: &mut Cx, root: &Root, base: &mut Game, mut r: R) -> R {
        use crate::exec::ParkStep;
        if cx.x.parking.parked.is_empty() {
            return r;
        }
        // Each entry: the script of the pass that parked the listener, and the listener's call number.
        let mut queue: std::collections::VecDeque<(Vec<ParkStep>, u32)> = std::collections::VecDeque::new();
        loop {
            if r.is_err() {
                // A further choice (the pass is replayed with its answer), or the flow was aborted.
                return r;
            }
            let prefix = std::mem::take(&mut cx.x.parking.script);
            for ord in std::mem::take(&mut cx.x.parking.parked) {
                queue.push_back((prefix.clone(), ord));
            }
            let Some((mut script, ord)) = queue.pop_front() else { return Ok(()) };
            if hook::is_over_or_ending(cx.g) {
                // `ActionQueueSet.CombatEnded` cancels the hook actions: the listeners never continue.
                return Ok(());
            }
            script.push(ParkStep { ord, state: Box::new(cx.g.clone()), cursor: cx.x.cursor });
            Self::complete_base(cx, base);
            cx.g.clone_from(base);
            cx.x.cursor = 0;
            cx.x.on_pause = None;
            cx.x.deferred_done = false;
            cx.x.log_muted = true;
            cx.x.parking.start_pass(script);
            let pass = Self::execute_root(cx, root);
            r = match pass {
                Err(Interrupt::Resumed) => {
                    let done = cx.x.parking.finished.take().expect("a resumed pass leaves its state");
                    cx.g.clone_from(&done);
                    cx.x.log_muted = false;
                    // `ActionExecutor`: `CheckWinCondition` after every action.
                    combat::check_win_condition(cx).map(|_| ())
                }
                Ok(()) => panic!("re-execution of {root:?} did not reach its parked listener"),
                other => {
                    cx.x.log_muted = false;
                    other
                }
            };
        }
    }

    fn execute_root(cx: &mut Cx, root: &Root) -> R {
        match root {
            Root::StartCombat(c) => {
                let setup = match c {
                    SandboxCombat::Encounter(e) => CombatSetup::Encounter(*e),
                    SandboxCombat::Monsters(m) => CombatSetup::Monsters(m.iter().map(|id| Spawn::new(*id)).collect()),
                    SandboxCombat::Spawns { layout, spawns } => {
                        let slots = layout.def().slots;
                        let spawn = |s: &SandboxSpawn| Spawn { monster: s.monster, slot: s.slot.map(|i| slots[i as usize]), setup: s.setup };
                        CombatSetup::Layout(*layout, spawns.iter().map(spawn).collect())
                    }
                };
                combat::start_combat(cx, setup)
            }
            Root::PlayCard { card, target } => combat::play_card_action(cx, *card, *target).map(|_| ()),
            Root::UsePotion { player, slot, target } => crate::potion::use_potion_action(cx, *player, *slot, *target),
            Root::EndTurn { player } => {
                crate::cmd::player::end_turn(cx, *player);
                Ok(())
            }
            Root::StartRun => run::start_run(cx),
            Root::Travel(c) => run::enter_map_coord(cx, *c),
            Root::DebugEvent(id) => run::debug_enter_event(cx, *id),
            Root::ActStartRoom => run::enter_act_start_room(cx),
            Root::DebugRewards(r) => run::rewards::offer_custom(cx, PlayerId::P0, r.clone()),
            Root::DebugFirstTurn => combat::first_turn(cx),
        }
    }

    fn run_root(&mut self, root: Root) {
        self.legal_valid = false;
        // Snapshot before the root so a mid-effect choice can replay it. The combat history is left
        // out (moved aside while copying) and only filled in if the snapshot is needed.
        let mut base = match self.scratch.take() {
            Some(b) => b,
            None => Box::new(self.g.clone()),
        };
        #[cfg(debug_assertions)]
        let full = self.g.clone();
        let mut x = Exec { log_enabled: self.log_enabled, ..Default::default() };
        match self.g.combat.as_deref_mut() {
            Some(c) => {
                let h = std::mem::take(&mut c.history);
                x.hist_base = Some((h.entries.len(), h.attack_results.len()));
                Game::clone_from(&mut base, &self.g);
                self.g.combat.as_deref_mut().expect("combat").history = h;
            }
            None => Game::clone_from(&mut base, &self.g),
        }
        let mut cx = Cx::new(&mut self.g, &mut x);
        let r = Self::execute(&mut cx, &root, &mut base);
        let delivered = x.log.len();
        self.log.append(&mut x.log);
        self.log_meta.append(&mut x.log_meta);
        match r {
            Ok(()) => {
                self.scratch = Some(base);
                self.continue_if_needed();
            }
            Err(Interrupt::Abort | Interrupt::Park | Interrupt::Resumed) => unreachable!("execute() only lets Suspend out"),
            Err(Interrupt::Suspend) => {
                Self::complete_base(&mut Cx::new(&mut self.g, &mut x), &mut base);
                #[cfg(debug_assertions)]
                assert!(*base == full, "the completed snapshot differs from the state before {root:?}");
                let request = x.request.take().expect("suspended without a request");
                self.pending = Some(Box::new(Pending { base: *base, root, answers: Vec::new(), request, partial: Vec::new(), delivered }));
            }
        }
    }

    /// Some roots end by scheduling a follow-up root (a commit point that replays never cross).
    fn continue_if_needed(&mut self) {
        if self.g.run.as_deref().is_some_and(|r| r.phase == run::types::Phase::ActStart) {
            self.run_root(Root::ActStartRoom);
        }
    }

    fn answer_pending(&mut self) {
        self.legal_valid = false;
        let mut p = self.pending.take().expect("no pending choice");
        let fp = fingerprint(&p.request);
        p.answers.push(Answer { picks: std::mem::take(&mut p.partial), fingerprint: fp, belt: None });
        self.replay(p);
    }

    /// A potion-belt action taken while a room screen is open: recorded in the answer list and
    /// performed by the choice primitive on replay, which then asks the same screen again.
    fn belt_pending(&mut self, action: crate::exec::BeltAction) {
        self.legal_valid = false;
        let mut p = self.pending.take().expect("no pending choice");
        p.partial.clear();
        p.answers.push(Answer { picks: Vec::new(), fingerprint: 0, belt: Some(action) });
        self.replay(p);
    }

    fn replay(&mut self, mut p: Box<Pending>) {
        self.g.clone_from(&p.base);
        let mut x = Exec { log_enabled: self.log_enabled, answers: std::mem::take(&mut p.answers), log_skip: p.delivered, ..Default::default() };
        let r = Self::execute(&mut Cx::new(&mut self.g, &mut x), &p.root, &mut p.base);
        p.delivered += x.log.len();
        self.log.append(&mut x.log);
        self.log_meta.append(&mut x.log_meta);
        match r {
            Ok(()) => {
                if self.verify_replay {
                    // The answers alone, applied in one uninterrupted execution without a log, must give
                    // the same game as the suspend-and-resume path just did.
                    let mut g2 = p.base.clone();
                    let mut x2 = Exec { log_enabled: false, answers: std::mem::take(&mut x.answers), ..Default::default() };
                    let r2 = Self::execute(&mut Cx::new(&mut g2, &mut x2), &p.root, &mut p.base);
                    assert!(matches!(r2, Ok(())), "replay check: second execution did not complete ({:?})", p.root);
                    assert!(g2 == self.g, "replay check: executing {:?} twice with the same answers gave different states", p.root);
                }
                self.continue_if_needed()
            }
            Err(Interrupt::Abort | Interrupt::Park | Interrupt::Resumed) => unreachable!("execute() only lets Suspend out"),
            Err(Interrupt::Suspend) => {
                p.request = x.request.take().expect("suspended without a request");
                p.answers = std::mem::take(&mut x.answers);
                self.pending = Some(p);
            }
        }
    }

    /// Runs engine commands directly against the game (test and sandbox setup). The closure
    /// must not raise a player choice.
    pub fn with_cx<T>(&mut self, f: impl FnOnce(&mut Cx) -> R<T>) -> T {
        self.legal_valid = false;
        let mut x = Exec { log_enabled: self.log_enabled, ..Default::default() };
        let r = f(&mut Cx::new(&mut self.g, &mut x));
        self.log.append(&mut x.log);
        self.log_meta.append(&mut x.log_meta);
        match r {
            Ok(v) => v,
            Err(Interrupt::Suspend) => panic!("with_cx: the closure raised a player choice"),
            Err(_) => panic!("with_cx: the closure aborted its flow"),
        }
    }

    /// Discards the finished combat (sandbox): frees its cards and creatures.
    pub fn end_combat(&mut self) {
        self.legal_valid = false;
        combat::dispose(&mut self.g);
    }

    /// Whether combat is currently being fought.
    pub fn in_combat(&self) -> bool {
        hook::in_progress(&self.g)
    }
}
