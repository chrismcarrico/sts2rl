// Generated from game/crates/sts2-runlog/src/schema.rs by `cargo test -p sts2-runlog --features ts`.
// Do not edit.

export const SCHEMA_VERSION = 4;

export type JsonValue = number | string | boolean | null | Array<JsonValue> | { [key in string]?: JsonValue };

export type Manifest = { schema_version: number, batch_id: string, created_unix: number, git_sha: string | null, 
/**
 * The command line that made the batch.
 */
command: Array<string>, 
/**
 * Policy name as given on the command line (`mix` names several).
 */
policy: string, spec: BatchSpec, status: BatchStatus, };

export type BatchSpec = { runs: number, first_seed: number, seed_prefix: string, players: number, characters: Array<string>, ascensions: Array<number>, max_steps: number, 
/**
 * Wall-clock budget per run (0: none).
 */
max_run_secs: number, 
/**
 * Augments every run got (`--augment` specs; a policy can add its own, see `RunHeader`).
 */
augments: Array<string>, };

export type BatchStatus = { finished: boolean, completed: number, 
/**
 * Runs that panicked (engine bugs); they have no files.
 */
crashed: Array<number>, wall_s: number, };

export type IndexEntry = { summary: RunSummary, 
/**
 * Path of the run document, relative to the batch directory.
 */
file: string, batch_id: string, run_id: number, seed: string, ascension: number, 
/**
 * Characters by seat.
 */
characters: Array<string>, policy: PolicyInfo, 
/**
 * Changes to the run's setup that are not part of the game (test settings), in the order
 * applied. Empty for an ordinary run.
 */
augments?: Array<Augment>, };

export type RunDoc = { schema_version: number, summary: RunSummary, 
/**
 * One per act entered, in order.
 */
acts: Array<ActMap>, 
/**
 * One per floor entered, in order.
 */
floors: Array<Floor>, 
/**
 * Every step as `[player, action code]`, in order (replay).
 */
actions: Array<[number, string]>, glossary: Glossary, batch_id: string, run_id: number, seed: string, ascension: number, 
/**
 * Characters by seat.
 */
characters: Array<string>, policy: PolicyInfo, 
/**
 * Changes to the run's setup that are not part of the game (test settings), in the order
 * applied. Empty for an ordinary run.
 */
augments?: Array<Augment>, };

export type RunHeader = { batch_id: string, run_id: number, seed: string, ascension: number, 
/**
 * Characters by seat.
 */
characters: Array<string>, policy: PolicyInfo, 
/**
 * Changes to the run's setup that are not part of the game (test settings), in the order
 * applied. Empty for an ordinary run.
 */
augments?: Array<Augment>, };

export type PolicyInfo = { name: string, 
/**
 * `scripted`, or later `agent`.
 */
kind: string, 
/**
 * Anything else the policy wants to note (an agent's checkpoint, say).
 */
details?: JsonValue | null, };

export type Augment = { 
/**
 * `tanky`, ...
 */
name: string, 
/**
 * Its settings (`{"hp": 2000000}` for tanky).
 */
params?: JsonValue | null, 
/**
 * The measures it makes incomparable with ordinary runs (`hp`, ...).
 */
affects?: Array<string>, };

export type RunSummary = { 
/**
 * `victory`, `defeat`, `truncated` (stopped by the step or time budget) or `stuck` (not
 * lost, but the engine offered nothing to do: an engine bug).
 */
outcome: string, 
/**
 * Last floor reached.
 */
floor: number, 
/**
 * 1-based act the run ended in.
 */
act: number, bosses_slain: number, elites_slain: number, combats: number, combats_won: number, death?: Death | null, steps: number, 
/**
 * Not deterministic; ignored by replay checks.
 */
wall_ms: number, final_state_hash: string, players: Array<PlayerEnd>, 
/**
 * Content the run met that the simulator has not ported yet (it does nothing in play), as
 * `kind:Id`. Results of such runs may be skewed.
 */
unported?: Array<string>, };

export type Death = { floor: number, room: string, encounter?: string | null, 
/**
 * The event, when an event option ended the run.
 */
event?: string | null, };

export type PlayerEnd = { seat: number, character: string, hp: number, max_hp: number, gold: number, alive: boolean, deck: Array<DeckCard>, relics: Array<RelicState>, potions: Array<string | null>, damage_dealt: number, damage_taken: number, cards_played: number, 
/**
 * Its sources summed over the run's fights, most damage first.
 */
sources?: Array<SourceStat>, };

export type ActMap = { 
/**
 * 1-based.
 */
act: number, id: string, points: Array<MapPoint>, 
/**
 * Indices into `points`.
 */
start: number, boss: number, second_boss?: number | null, 
/**
 * The points travelled to, in order.
 */
path: Array<PathStep>, };

export type MapPoint = { col: number, row: number, 
/**
 * `Monster`, `Elite`, `Unknown` (a `?`), `Shop`, `RestSite`, `Treasure`, `Boss`, `Ancient`.
 */
ty: string, 
/**
 * Indices into the act's `points`.
 */
children: Array<number>, };

export type PathStep = { col: number, row: number, floor: number, };

export type Floor = { floor: number, 
/**
 * 1-based.
 */
act: number, 
/**
 * The map point, when the floor was reached by travelling.
 */
coord?: [number, number] | null, 
/**
 * Its map type (a `?` stays `Unknown`; `room` says what it turned out to be).
 */
point?: string | null, 
/**
 * The room type: `Monster`, `Elite`, `Boss`, `Event`, `Shop`, `RestSite`, `Treasure`, ...
 */
room: string, 
/**
 * The first fight on the floor.
 */
encounter?: string | null, event?: string | null, 
/**
 * First and last step taken on the floor.
 */
steps: [number, number], 
/**
 * Each player on arriving and on leaving.
 */
enter: Array<PlayerState>, exit: Array<PlayerState>, 
/**
 * What changed between `enter` and `exit`, for the players something changed for.
 */
changes: Array<Changes>, 
/**
 * What happened, in order.
 */
items: Array<Item>, };

export type PlayerState = { seat: number, hp: number, max_hp: number, gold: number, 
/**
 * In deck order.
 */
deck: Array<DeckCard>, relics: Array<RelicState>, 
/**
 * By belt slot.
 */
potions: Array<string | null>, };

export type DeckCard = { key: string, 
/**
 * Which copy this is: unique within the run, kept through upgrades and enchantments, so one
 * copy can be followed from the floor it was added on. Fight cards point back at it
 * ([`HandCard::copy`], [`CombatAction::copy`]).
 */
copy: number, 
/**
 * Enchantments and afflictions, as shown on the card (`Sharp 2`).
 */
mods?: Array<string>, };

export type RelicState = { key: string, 
/**
 * The counter shown on it, if it has one.
 */
counter?: number | null, 
/**
 * Shown as used up (greyed out).
 */
used_up?: boolean, };

export type Changes = { seat: number, hp: number, max_hp: number, gold: number, cards_added?: Array<string>, cards_removed?: Array<string>, 
/**
 * Cards whose upgrade went up, by their new key.
 */
cards_upgraded?: Array<string>, 
/**
 * Cards whose enchantments or afflictions changed, by key.
 */
cards_modded?: Array<string>, relics_added?: Array<string>, relics_removed?: Array<string>, potions_added?: Array<string>, potions_removed?: Array<string>, };

export type Item = { "type": "decision" } & Decision | { "type": "combat" } & Combat | { "type": "step" } & Step;

export type Decision = { 
/**
 * The engine's `SelectKind` (`CardReward`, `Rewards`, `RestSite`, `Shop`, `Event`,
 * `DeckForRemoval`, ...), or `Map`.
 */
kind: string, player: number, 
/**
 * The screen's heading.
 */
title: string, prompt?: string | null, 
/**
 * What asked: the event, relic or card, by id.
 */
source?: string | null, 
/**
 * An event page's text (each page of an event is its own decision).
 */
page?: string | null, 
/**
 * The text an event closed with, on the decision that ended it.
 */
closing?: string | null, 
/**
 * The deciding player just before deciding.
 */
hp: number, max_hp: number, gold: number, options: Array<OptionInfo>, 
/**
 * How many options may be picked.
 */
min: number, max: number, can_skip: boolean, 
/**
 * Indices into `options`, in pick order.
 */
picked: Array<number>, 
/**
 * Declined with nothing picked.
 */
skipped: boolean, 
/**
 * The decision was still open when the run ended.
 */
unfinished?: boolean, 
/**
 * What changed from just before the decision to just after it (all players).
 */
changes: Array<Changes>, 
/**
 * The engine steps that made the decision (several for a multi-pick).
 */
steps: Array<StepInfo>, 
/**
 * What the steps did (gold, relics, ...).
 */
events?: Array<Event>, };

export type OptionInfo = { label: string, 
/**
 * `card`, `card_reward`, `bundle`, `relic`, `potion`, `gold`, `remove_card`, `skip`,
 * `reroll`, `alt`, `shop_card`, `shop_relic`, `shop_potion`, `shop_removal`, `rest`,
 * `event_option`, `text`, `cell`, `linked`, `map`, `option`.
 */
kind: string, 
/**
 * The card key, relic, potion, rest option, event option key or map point type.
 */
id?: string | null, 
/**
 * Cards inside a card reward or bundle.
 */
cards?: Array<string> | null, 
/**
 * A relic an event option grants.
 */
relic?: string | null, 
/**
 * Shop price.
 */
cost?: number | null, 
/**
 * Gold amount.
 */
amount?: number | null, 
/**
 * Map point or grid cell.
 */
at?: [number, number] | null, 
/**
 * A description (event and rest options).
 */
text?: string | null, 
/**
 * Locked or not affordable.
 */
disabled?: boolean, };

export type StepInfo = { step: number, 
/**
 * The legal actions, as codes.
 */
legal: Array<string>, 
/**
 * Index into `legal`.
 */
taken: number, 
/**
 * The policy's view of the step (agents), aligned with `legal`.
 */
policy?: PolicyOutput | null, };

export type PolicyOutput = { 
/**
 * Probability of each legal action.
 */
probs?: Array<number> | null, 
/**
 * The value estimate of the state.
 */
value?: number | null, extra?: JsonValue | null, };

export type Step = { player: number, label: string, events?: Array<Event>, step: number, 
/**
 * The legal actions, as codes.
 */
legal: Array<string>, 
/**
 * Index into `legal`.
 */
taken: number, 
/**
 * The policy's view of the step (agents), aligned with `legal`.
 */
policy?: PolicyOutput | null, };

export type Combat = { 
/**
 * 0-based index of the fight in the run.
 */
idx: number, encounter?: string | null, room: string, 
/**
 * Distinct monster ids that took part, spawned ones included.
 */
enemies: Array<string>, 
/**
 * `win`, `loss` or `unfinished` (the run stopped during it).
 */
result: string, rounds: number, players: Array<CombatPlayer>, 
/**
 * Everyone who took part, by combat id.
 */
creatures: Array<CreatureInfo>, 
/**
 * What the enemies' moves and powers did.
 */
enemy_sources?: Array<SourceStat>, 
/**
 * What happened before the first action (relics, opening draws, intents).
 */
start_events: Array<Event>, actions: Array<CombatAction>, };

export type CombatPlayer = { seat: number, hp_start: number, hp_end: number, max_hp: number, 
/**
 * Damage dealt to enemies by the player's sources (its cards, relics, potions, orbs, pets
 * and the powers it applied), blocked + unblocked: the sum of its `sources` damage.
 */
damage_dealt: number, 
/**
 * Unblocked damage received.
 */
damage_taken: number, 
/**
 * Damage absorbed by block.
 */
damage_blocked: number, 
/**
 * Block the player received (from anyone; its `sources` count block it gave).
 */
block_gained: number, cards_played: number, energy_spent: number, potions_used: number, kills: number, 
/**
 * The player's sources (its cards, relics, potions, orbs, the powers it applied), most
 * damage first.
 */
sources?: Array<SourceStat>, };

export type CreatureInfo = { cid: number, 
/**
 * `player`, `pet` or `monster`.
 */
kind: string, 
/**
 * The seat of a player, or of a pet's owner.
 */
seat?: number | null, monster?: string | null, };

export type CombatAction = { player: number, round: number, 
/**
 * `play`, `potion`, `discard_potion`, `end_turn`, or for a choice made inside the fight
 * (pick cards from the hand, a pile, a generated set) `select`, `deselect`, `confirm`, `skip`.
 */
kind: string, 
/**
 * The card played (its key and uid).
 */
card?: string | null, uid?: number | null, 
/**
 * The deck copy the played card came from ([`DeckCard::copy`]); none for generated cards.
 */
copy?: number | null, potion?: string | null, target?: number | null, 
/**
 * The open choice, for choice steps.
 */
choice?: ChoiceCtx | null, state: CombatState, 
/**
 * What the step did, in order. The step that ends a turn also holds the enemies' turn.
 */
events: Array<Event>, step: number, 
/**
 * The legal actions, as codes.
 */
legal: Array<string>, 
/**
 * Index into `legal`.
 */
taken: number, 
/**
 * The policy's view of the step (agents), aligned with `legal`.
 */
policy?: PolicyOutput | null, };

export type ChoiceCtx = { kind: string, title: string, prompt?: string | null, options: Array<string>, min: number, max: number, 
/**
 * Picks made before this step.
 */
picked: Array<number>, };

export type CombatState = { players: Array<CombatPlayerState>, pets?: Array<CreatureState>, enemies: Array<CreatureState>, };

export type CombatPlayerState = { seat: number, hp: number, max_hp: number, block: number, energy: number, max_energy: number, stars?: number, powers?: Array<PowerState>, orbs?: Array<OrbState>, orb_slots?: number, hand: Array<HandCard>, 
/**
 * Pile sizes.
 */
draw: number, discard: number, exhaust: number, 
/**
 * What the piles hold, on the player's first action of each round (pile sizes can reach
 * thousands of generated cards in long fights; the `draw`/`move` events say what changes
 * in between).
 */
piles?: Piles | null, 
/**
 * The relics with their counters, when they differ from the last time they were recorded in
 * this fight (always on the player's first action); carry the last one forward.
 */
relics?: Array<RelicState> | null, potions: Array<string | null>, 
/**
 * Already ended its turn (co-op: waiting on the others).
 */
ended_turn?: boolean, };

export type Piles = { draw: { [key in string]: number }, discard: { [key in string]: number }, exhaust: { [key in string]: number }, };

export type HandCard = { card: string, uid: number, 
/**
 * The deck copy it came from ([`DeckCard::copy`]); none for generated cards.
 */
copy?: number | null, 
/**
 * The cost on the card's face (`X`, a number, or empty for unplayable cards; `★` for stars).
 */
cost: string, playable: boolean, 
/**
 * Enchantments and afflictions.
 */
mods?: Array<string>, };

export type CreatureState = { cid: number, monster?: string | null, hp: number, max_hp: number, block: number, powers?: Array<PowerState>, intents?: Array<IntentState>, 
/**
 * Display name of the next move.
 */
next_move?: string | null, };

export type PowerState = { id: string, amount: number, };

export type IntentState = { 
/**
 * `attack`, `death_blow`, `buff`, `debuff`, `defend`, `status`, `summon`, `stun`, `sleep`,
 * `heal`, `card_debuff`, `escape`, `unknown`.
 */
kind: string, 
/**
 * Damage per hit after modifiers, against each player by seat (attacks only).
 */
damage?: Array<number>, hits?: number | null, 
/**
 * Status cards it adds.
 */
cards?: number | null, };

export type OrbState = { id: string, passive: number, evoke: number, };

export type Event = { 
/**
 * The card, relic, power, potion, orb or monster whose effect this was.
 */
by?: Source | null, 
/**
 * What changed the amount (damage, block, energy, gold, a turn's draw): Strength,
 * Vulnerable, a relic, ...
 */
mods?: Array<Source>, } & ({ "t": "play", card: string, uid: number, seat: number, target?: number | null, } | { "t": "draw", card: string, } | { "t": "move", card: string, from: string, to: string, } | { "t": "shuffle" } | { "t": "damage", src?: number | null, tgt: number, blocked: number, unblocked: number, killed?: boolean, } | { "t": "block", tgt: number, amount: number, } | { "t": "heal", tgt: number, amount: number, } | { "t": "max_hp", tgt: number, delta: number, } | { "t": "power", tgt: number, id: string, amount: number, total: number, } | { "t": "power_removed", tgt: number, id: string, } | { "t": "died", cid: number, } | { "t": "spawn", cid: number, monster?: string | null, } | { "t": "monster_move", cid: number, monster: string, name: string, } | { "t": "energy", delta: number, } | { "t": "hand_draw", seat: number, count: number, } | { "t": "stars", delta: number, } | { "t": "gold", delta: number, } | { "t": "turn", side: string, round: number, } | { "t": "combat_start" } | { "t": "combat_end", victory: boolean, } | { "t": "potion", id: string, } | { "t": "relic", id: string, } | { "t": "channel", orb: string, } | { "t": "evoke", orb: string, } | { "t": "text", text: string, });

export type Source = { 
/**
 * `card`, `relic`, `power`, `potion`, `orb`, `monster`, `enchantment`, `affliction`.
 */
kind: string, 
/**
 * Its id (a card's key).
 */
id: string, 
/**
 * The player it belongs to or works for: a card's, relic's, potion's or orb's owner, a
 * power's applier (or owner) when that is a player or pet.
 */
seat?: number | null, 
/**
 * The creature: a power's owner, a monster.
 */
cid?: number | null, };

export type SourceStat = { kind: string, id: string, 
/**
 * Damage dealt to enemies (blocked + unblocked).
 */
damage?: number, 
/**
 * Unblocked damage dealt to players.
 */
damage_to_players?: number, 
/**
 * Block given to players.
 */
block?: number, heal?: number, kills?: number, 
/**
 * Times it ran and did something (a card play, a relic or power going off).
 */
triggers?: number, 
/**
 * Amounts it changed: damage, block, energy, gold, a turn's draw.
 */
modified?: number, };

export type Ev = { "t": "play", card: string, uid: number, seat: number, target?: number | null, } | { "t": "draw", card: string, } | { "t": "move", card: string, from: string, to: string, } | { "t": "shuffle" } | { "t": "damage", src?: number | null, tgt: number, blocked: number, unblocked: number, killed?: boolean, } | { "t": "block", tgt: number, amount: number, } | { "t": "heal", tgt: number, amount: number, } | { "t": "max_hp", tgt: number, delta: number, } | { "t": "power", tgt: number, id: string, amount: number, total: number, } | { "t": "power_removed", tgt: number, id: string, } | { "t": "died", cid: number, } | { "t": "spawn", cid: number, monster?: string | null, } | { "t": "monster_move", cid: number, monster: string, name: string, } | { "t": "energy", delta: number, } | { "t": "hand_draw", seat: number, count: number, } | { "t": "stars", delta: number, } | { "t": "gold", delta: number, } | { "t": "turn", side: string, round: number, } | { "t": "combat_start" } | { "t": "combat_end", victory: boolean, } | { "t": "potion", id: string, } | { "t": "relic", id: string, } | { "t": "channel", orb: string, } | { "t": "evoke", orb: string, } | { "t": "text", text: string, };

export type Glossary = { cards: { [key in string]: Entry }, relics: { [key in string]: Entry }, potions: { [key in string]: Entry }, powers: { [key in string]: Entry }, orbs: { [key in string]: Entry }, monsters: { [key in string]: Entry }, encounters: { [key in string]: Entry }, events: { [key in string]: Entry }, acts: { [key in string]: Entry }, characters: { [key in string]: Entry }, enchantments: { [key in string]: Entry }, afflictions: { [key in string]: Entry }, };

export type Entry = { name: string, text?: string | null, 
/**
 * Card type, power type (`buff`/`debuff`), ...
 */
kind?: string | null, rarity?: string | null, 
/**
 * A card's cost as printed.
 */
cost?: string | null, 
/**
 * Not ported to the simulator yet: it does nothing in play.
 */
unported?: boolean, };

