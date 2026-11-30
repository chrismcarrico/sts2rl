# sts2-runlog

Records simulator runs as **run logs**: one document per run, with every decision and every fight
action, the options each one had, what was picked, and what happened next. The run dashboard
(`dashboard/` at the repository root) reads these.

```sh
cd game
cargo run --release -p sts2-runlog -- run --policy mix --runs 500 --name my-batch
cargo run --release -p sts2-runlog -- replay ../runlogs/my-batch   # replays every run, checks it matches
cargo run --release -p sts2-runlog -- cat ../runlogs/my-batch 3    # one run as indented JSON
cargo run --release -p sts2-runlog -- summary ../runlogs/my-batch
```

`run` options: `--policy random|greedy|mix`, `--augment NAME[=VALUE]` (repeatable; see
[Augments](#augments)), `--runs N`, `--first-seed S`, `--seed-prefix P`,
`--players 1..4`, `--characters all|Ironclad,Silent,...`, `--ascension A|A..B`, `--max-steps N`,
`--max-run-secs S`, `--threads N`, `--out DIR` (default `runlogs/` at the repository root),
`--check` (engine invariants after every step), `--force` (overwrite the batch).

## A batch directory

```text
runlogs/<batch>/
  manifest.json          how the batch was made (command, git sha, spec) and its status
  index.jsonl            one line per finished run: header + summary + file name
  runs/000003.json.gz    one run document per run (gzipped JSON)
```

Runs are written as they finish. A run's file is written in full before its index line goes
in, so you can read a batch while it is still being recorded and never see half a run.

## The run document

The Rust types in `src/schema.rs` are the reference; this is a map of them.

```text
RunDoc
├─ batch_id, run_id, seed, ascension, characters[seat], policy {name, kind},
│  augments[] {name, params, affects}
├─ summary      outcome (victory | defeat | truncated | stuck), floor, act, bosses/elites slain,
│               combats, death {floor, room, encounter|event}, steps, final_state_hash,
│               players[seat] {hp, gold, deck, relics, potions, damage dealt/taken, cards played,
│                              sources[] (what each card/relic/power did over the run)},
│               unported[] (content met that the simulator has not ported)
├─ acts[]       act map: points {col, row, ty, children}, start, boss, path [{col, row, floor}]
├─ floors[]
│   ├─ floor, act, coord, point (map type), room (what it was), encounter, event, steps [first, last]
│   ├─ enter[seat], exit[seat]    hp, max_hp, gold, deck[] {key, copy, mods}, relics[] {key,
│   │                             counter, used_up}, potions
│   ├─ changes[]                  per seat: hp/gold/max_hp deltas, cards added/removed/upgraded/
│   │                             modded, relics and potions added/removed
│   └─ items[] in order, each one of:
│       ├─ decision   kind, title, prompt, source, page/closing (event text), hp/gold before,
│       │             options[], picked[], skipped,
│       │             changes[], steps[] {step, legal[], taken, policy?}, events[]
│       ├─ combat     encounter, enemies, result (win | loss | unfinished), rounds,
│       │             players[] totals + sources[], enemy_sources[], creatures[] (cid -> who),
│       │             start_events[],
│       │             actions[] {player, round, kind, card, copy, target, choice?, step, legal[], taken,
│       │                        policy?, state (the board before), events[] (what it did)}
│       └─ step       anything else (using a potion on a room screen)
├─ actions[]    every step as [player, action code], in order
└─ glossary     name/text/kind/rarity/cost of every card, relic, potion, power, orb, monster,
                encounter, event, act and character the run uses
```

### Conventions

- **Ids** are engine variant names (`Bash`, `Anchor`, `JawWorm`, `SkulkingColonyElite`). A
  **card key** is the id plus `+` for one upgrade, or `+N` for more (`Bash+`, `SearingBlow+3`).
  Every id in the document has a `glossary` entry with its display name and text, so a run file
  can be read on its own.
- In a fight, creatures are named by their combat id **`cid`**: players are `0..players`, and
  `combat.creatures` says who the rest are (monsters, and pets like Osty).
- **Action codes**: `play:2>5` (play hand card 2 at creature 5), `play:0`, `potion:1>5`,
  `discard_potion:1`, `end_turn`, `select:3`, `deselect:3`, `confirm`, `skip`, `travel:3,4`.
  Every step lists all its `legal` codes, and `taken` is the index of the chosen one.
- **Events** are `{"t": <type>, ...fields, "by": <source>, "mods": [<source>...]}`: `by` is what
  did it, `mods` what changed its amount (see [Attribution](#attribution)).
- **`policy`** on a step is empty for scripted runs. For agent runs it will hold `probs` (one per
  legal action), a `value` estimate, and anything else the agent reports.

### Where things are filed

- **Every engine step appears exactly once**: as a fight action, as one of a decision's
  `steps`, or as a `step` item. `actions[]` lists them all in order, which is what `replay` plays.
- A map choice is the **first item of the floor it led to**, so clicking a floor shows how you got
  there (including the alternatives). In co-op, every player's vote is there.
- Other decisions go on the floor they began on. The "proceed" off a boss's rewards screen stays
  with the boss, even though it is what moves the game into the next act; whatever changed in
  between acts (a boss card taken after the act changed) is merged into the boss's floor too.
- A fight is filed when it ends: after the decision that started it (an event's "fight" option),
  before its rewards. The step that starts a fight keeps its events up to `combat_start`; the rest
  become the fight's `start_events` (opening relics, first draw, intents).
- A multi-pick selection (`select`, `select`, `confirm`) is **one decision** with several steps.
- Each fight action's `state` is the board **before** it. Its `events` are what it did, and an
  `end_turn` also holds the whole enemy turn and the next turn's draw.
- Pile **sizes** are on every action. Pile **contents** (card -> count) only appear on each
  player's first action of a round: in long fights the piles can reach thousands of generated
  cards. The `draw` and `move` events say what changed in between.

### Examples

These come from a recorded run, trimmed. That run was tanky (a 2,000,000 HP pool, `--augment tanky`),
so the HP numbers here are scaled down to a normal pool for readability.

A card reward:

```json
{"type": "decision", "kind": "CardReward", "player": 0, "title": "Choose a Card", "source": "Monster",
 "hp": 61, "max_hp": 80, "gold": 118,
 "options": [{"label": "Invoke", "kind": "card", "id": "Invoke"},
             {"label": "Drain Power", "kind": "card", "id": "DrainPower"},
             {"label": "Bone Shards", "kind": "card", "id": "BoneShards"},
             {"label": "Skip", "kind": "skip"}],
 "min": 1, "max": 1, "can_skip": false, "picked": [2], "skipped": false,
 "changes": [{"seat": 0, "hp": 0, "max_hp": 0, "gold": 0, "cards_added": ["BoneShards"]}],
 "steps": [{"step": 72, "legal": ["select:0", "select:1", "select:2", "select:3"], "taken": 2}]}
```

A rest site: options carry their text, e.g. `{"label": "Rest", "kind": "rest", "id": "Heal",
"text": "Heal for 30% of your Max HP (24)."}`. A map choice has one option per reachable point:
`{"label": "Elite", "kind": "map", "id": "Elite", "at": [3, 4]}`.

A deck card is `{"key": "Bash+", "copy": 4, "mods": ["Sharp 2"]}`. `copy` numbers each card copy
for the whole run and survives upgrades and enchantments, so a copy can be followed from the floor
it was added on. Fight cards carry the copy they came from (`hand[].copy`, the action's `copy`;
none for cards generated in the fight). Intent `damage` is per hit against each player, by seat.
A player's `relics` (with their counters) appear in a fight action when they changed since the
last time, and always on the player's first action of the fight.

A fight action (trimmed):

```json
{"player": 0, "round": 1, "kind": "play", "card": "DefendNecrobinder", "uid": 26, "step": 189,
 "legal": ["play:0>1", "play:1", "play:2", "play:3", "play:4", "play:5>1", "play:6>1", "end_turn"], "taken": 2,
 "state": {
   "players": [{"seat": 0, "hp": 58, "max_hp": 66, "block": 0, "energy": 4, "max_energy": 3,
                "hand": [{"card": "StrikeNecrobinder", "uid": 19, "copy": 3, "cost": "1", "playable": true}, "..."],
                "draw": 8, "discard": 0, "exhaust": 0,
                "piles": {"draw": {"BoneShards": 1, "DefendNecrobinder": 2, "...": 1}, "discard": {}, "exhaust": {}},
                "relics": [{"key": "BoundPhylactery"}], "potions": [null, null, null]}],
   "pets": [{"cid": 2, "monster": "Osty", "hp": 1, "max_hp": 1, "block": 0, "powers": [{"id": "DieForYouPower", "amount": 1}]}],
   "enemies": [{"cid": 1, "monster": "SkulkingColony", "hp": 75, "max_hp": 75, "block": 0,
                "powers": [{"id": "HardenedShellPower", "amount": 20}],
                "intents": [{"kind": "attack", "damage": [14], "hits": 1}], "next_move": "Zoom"}]},
 "events": [{"t": "energy", "delta": -1}, {"t": "play", "card": "DefendNecrobinder", "uid": 26, "seat": 0},
            {"t": "block", "tgt": 0, "amount": 5}, {"t": "move", "card": "DefendNecrobinder", "from": "play", "to": "discard"}]}
```

Event types (`t`): `play`, `draw`, `move`, `shuffle`, `damage` (src, tgt, blocked, unblocked,
killed), `block`, `heal`, `max_hp`, `power` (amount changed, new total), `power_removed`, `died`,
`spawn`, `monster_move`, `energy`, `hand_draw` (seat, count: only when something changed the
turn's draw), `stars`, `gold`, `turn` (side, round), `combat_start`,
`combat_end`, `potion`, `relic`, `channel`, `evoke`, `text`.

## Attribution

Every event says what caused it, in `by`. A **source** is
`{"kind", "id", "seat"?, "cid"?}`, where `kind` is `card`, `relic`, `power`, `potion`, `orb`,
`monster`, `enchantment` or `affliction`. `seat` is the player the source works for, and `cid`
is the creature (a power's owner, a monster).

```json
{"t": "damage", "src": 0, "tgt": 1, "blocked": 0, "unblocked": 4,
 "by": {"kind": "card", "id": "StrikeSilent", "seat": 0},
 "mods": [{"kind": "power", "id": "ShrinkPower", "seat": 0, "cid": 0}]}
{"t": "damage", "tgt": 1, "blocked": 0, "unblocked": 5,
 "by": {"kind": "power", "id": "PoisonPower", "seat": 0, "cid": 1}}
{"t": "power", "tgt": 0, "id": "StrengthPower", "amount": 1, "total": 1,
 "by": {"kind": "relic", "id": "Shuriken", "seat": 0}}
```

- The engine tracks which card, relic, power, potion, orb or monster move is running, and stamps
  each log entry with the innermost one (`Sim::drain_log`). A relic that triggers during a card
  play is the relic; the card's own damage is the card.
- A **power** works for the player who applied it. Poison ticking on an enemy is the Silent's,
  and Thorns that Defect gave an ally is Defect's.
- `mods` lists the models that changed an amount: damage and block (Strength, Vulnerable, Weak,
  relics that add damage), energy gained or refilled (Ectoplasm, energy-gain modifiers), gold
  gained, and the turn's draw (a `hand_draw` event, e.g. Ring of the Snake).
- Game rules have no source: the turn's draw, the energy refill, end-of-turn discards, the co-op
  revive. Every hit and every block has one. Relics that only change such a number show up in
  `mods` (and in `modified`), not as triggers.

Per fight, each `players[].sources[]` entry is a `SourceStat`: `damage` (to enemies),
`damage_to_players`, `block` (given), `heal`, `kills`, `triggers` (times it went off and did
something, e.g. a card play or a relic firing) and `modified` (amounts it changed). Entries are
sorted by damage. `enemy_sources[]` is the same for the enemies' moves and powers.
`summary.players[].sources[]` sums them over the run. A player's `damage_dealt` is exactly the
sum of its sources' damage. `block_gained` is block received, so in co-op it only matches block
given at the party level.

**Unported content** does nothing in play. It is marked `"unported": true` in the glossary and
listed in `summary.unported` as `kind:Id`, so skewed runs can be filtered out. Today
`sts2::unported()` is empty, so nothing is marked.

## Augments

An augment changes a run's setup with something that is not part of the game: a test setting,
applied before the first step. Each run lists its augments in `augments`, each with its
`params` and the measures it `affects` (makes incomparable with ordinary runs). A reader can set
augmented runs apart without knowing every augment.

| name | `--augment` | params | affects | what it does |
|---|---|---|---|---|
| `tanky` | `tanky` or `tanky=HP` | `{"hp": 2000000}` | `hp` | the players start with a huge HP pool, so weak policies reach the later acts |

| `scenario` | (recorded by the RL environment) | the staged fight's setup | `run` | a combat-mode episode: one fight in a sandbox, no run around it |

`--augment` applies to every run of a batch. A policy can add its own per run: `mix` makes one
run in eight tanky (played by greedy). `replay` re-applies each run's recorded augments (and skips runs with a `scenario`, which it
cannot set up), uses each run's own characters and ascension, and compares everything but a
policy's recorded view (probabilities, values), which cannot be replayed. New
augments go in `src/augments.rs`.

## Guarantees

`tests/runlog.rs` checks these on real runs (solo, co-op and long tanky runs):

- every step is filed exactly once, and its `legal[taken]` matches `actions[step]`;
- every option a decision could select is in its `options` list;
- floors chain (`floors[n].exit == floors[n+1].enter`);
- every card and relic used has a glossary entry;
- every hit and every block has a source, each player's source damage sums to its
  `damage_dealt`, and block given equals block received across the party;
- documents survive a JSON round trip, and replaying `actions` rebuilds an identical document.

## Sizes

Measured on this machine: about 28 KB per scripted run compressed, with 500 runs recorded in about
2.6 s on 24 threads. A full three-act run is 1–2 MB of JSON uncompressed (about 200 KB gzipped). A
pathological fight of thousands of actions (a tanky run) can reach about 16 MB uncompressed.
