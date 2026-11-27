# sts2 — a Slay the Spire 2 simulator

A headless, deterministic re-implementation of Slay the Spire 2 (v0.107.1 logic) in Rust, built to
be driven by agents: every decision is one action from a list of legal actions, state is cheap to
clone, and the same seed and actions always give the same game.

Scope: runs at ascension 0–10 with everything unlocked — five characters, their cards, relics,
potions, powers, monsters, encounters, events and ancients — for one player or a co-op party of
2 to 4 (see *Co-op* below). No custom modifiers, daily runs or unlock progression.

Fidelity: the game logic is a port of the decompiled C# (kept next to each class as comments),
including its RNG streams, .NET collection ordering and decimal arithmetic. Seeds are intended to
reproduce the original's rolls; map generation is checked against the original map code compiled
as an oracle. It has not been diffed against the running game.

## Layout

| Path | What |
|---|---|
| `crates/sts2-core` | Engine: state, hooks, commands, combat, run layer, map generation, API |
| `crates/sts2-content-*` | One file per game class (cards, powers, relics, monsters, potions, events, ...) |
| `crates/sts2` | Facade: registers all content; integration tests, examples |
| `crates/sts2-tui` | Full-screen terminal client |
| `crates/sts2-agent` | What an agent sees and does: observation view, action numbering, tensor encoding |
| `crates/sts2-py` | Python binding (the `sts2rl` package in `../env`) |
| `oracle/` | C# project that compiles original RNG/map sources to produce golden test data |
| `tools/`, `xtask/` | Code generation and porting tools (`cargo xtask gen|scaffold|status|gate`) |
| `port/` | Porting guide, per-package notes and engine requests |

## Play

```
cargo run --release -p sts2-tui -- --character ironclad --ascension 0 [--seed SEED]
cargo run --release -p sts2-tui -- --agent random --delay 50     # watch a random agent
```

`?` shows the keys. `S`/`L` save and load.

## Use as a library

```rust
use sts2::*;

sts2::init();                                   // install the content registry (idempotent)
let mut sim = Sim::new_run("MYSEED", CharacterId::Silent, 5);
while !matches!(sim.context(), Context::RunOver { .. }) {
    let actions = sim.legal_actions().to_vec(); // never empty until the run is over
    let action = actions[0];                    // your policy here
    sim.step(action);
}
```

- `sim.context()` says what kind of decision is pending: `Map`, `CombatPlay`, or
  `Choice(kind)` (card selections, rewards, card reward, shop, rest site, treasure, event page,
  potion discard). For a `Choice`, `sim.pending_choice()` gives the options
  (`ChoiceRequest.cards` / `.items`, min/max picks).
- `Action`: `PlayCard { hand, target }`, `UsePotion`, `DiscardPotion`, `EndTurn`, `Select { idx }`,
  `Confirm`, `Skip`, `Travel { col, row }`.
- All state is plain public data under `sim.g` (`player`, `creatures`, `cards`, `combat`, `run()`);
  `sts2_core::view` has helpers for previewed card numbers and monster intents.
- `sim.clone()` / `sim.g.clone_from(..)` for search; `sim.state_hash()`; `sim.save(path)` /
  `Sim::load(path)`; `sim.drain_events()` for a structured log of what happened.
- `Sim::sandbox(&SandboxSpec)` + `start_combat(..)` runs a single fight with any deck, relics and
  enemies, without a run (`SandboxCombat::Spawns` for monsters that need an encounter's slots).

A choice raised in the middle of an effect (pick a card to exhaust, a relic pickup that asks a
question, an event option) is answered like any other action; internally the engine re-runs the
interrupted operation from a snapshot with the answer supplied, so state you observe while a
choice is pending is the partially executed state.

## Co-op

```rust
let mut sim = Sim::new_coop_run("MYSEED", &[CharacterId::Ironclad, CharacterId::Silent], 0);
while let Some(&who) = sim.acting_players().first() {   // the players the game waits on
    let a = sim.legal_actions_for(who)[0];               // that player's policy here
    sim.step_as(who, a);
}
```

- Player `k` (`PlayerId(k)`) is creature `k`. Each has their own deck, relics, potions, gold,
  odds, relic bag and RNG set (`g.player(p)`), and in combat their own hand, piles, energy, stars,
  orbs and pets (`g.pc(p)`). Every card, relic, potion and orb knows its owner (`g.owner(m)`).
- `acting_players()`: the chooser of a pending choice; in a combat's play phase every living
  player who has not ended the turn; on the map every living player who has not voted. One
  action at a time, from any of them (`legal_actions_for(p)` / `step_as(p, a)`);
  `legal_actions()` / `step()` act for the first one, which keeps single-player code unchanged.
- Combat: the enemy turn starts once every living player has ended theirs; the fight (and the
  run) is lost only when every player is dead; the dead are revived at 1 HP after a win.
  `AnyAlly` cards and `AnyPlayer` potions target teammates.
- Rooms: every player gets their own rewards, shop, rest-site and treasure screens, one after
  another in slot order; events run per player unless shared (then for the first living player);
  the party travels by vote. A player who died outside combat sits out rooms and votes until
  the party wins its next fight, which revives them.
- `Sim::sandbox_coop(&[spec, ...])` for co-op fights without a run.
- With several players, enemies' HP and some of their powers scale, multiplayer-only cards enter
  the pools, and the content's owner filters and player counts (all restored from the C#) apply.
- What could not be ported exactly — the original's synchronizers for simultaneous screens and
  votes, the bodies of a few scaling formulas, the multiplayer map generator — is approximated and
  marked `MP-APPROX` in the code; the list is in `port/MP_STATUS.md`. Co-op has no oracle and no
  recorded behaviour to compare with.
- Single-player behaviour is unchanged: `tests/sp_digest.rs` replays a fixed batch of runs against
  a recording made before the multiplayer work.

## How faithful is it

- RNG, .NET collection/decimal behaviour and both act-map generators are checked against the
  original code compiled as an oracle (`oracle/`), as are run setup, room-type odds, combat
  rewards, card rolls, relic pulls, potion rolls and merchant inventories (`golden_run` tests).
- Every engine area and every content class has had an independent line-by-line review against
  the decompiled C#; findings and their status are in `port/review/STATUS.md`.
- Combat itself has no oracle: it rests on the literal port, that review, ~1,700 tests and fuzzing.
- A player choice raised from inside a death hook during a card play or potion use waits for the
  action to finish, as in the original (and is dropped if the combat ends first); during a combat's
  first turn start it waits for the play phase. At turn end, the listeners after one that asks a
  choice run before the choice is answered.
- Every class is exercised by a recorded fuzz batch or a directed test, except a checked list of
  multiplayer-only and unreferenced classes (`crates/sts2/tests/coverage_sweep.rs`); the
  multiplayer-only ones have two-player tests (`crates/sts2/tests/mp_*.rs`).
- Remaining known differences are low severity and listed in `port/review/STATUS.md`.
- Things that depend on a profile are fixed: everything unlocked, no cross-run progress.

## Verify

```
cargo test --workspace                                   # unit, package and golden tests
cargo run --release -p sts2 --example fuzz -- 2000       # random/greedy/high-HP runs with invariant, replay and save checks
cargo run --release -p sts2 --example fuzz -- 400 0 --players 3   # the same for co-op parties
cargo xtask mp-audit                                     # C# multiplayer logic acknowledged in every content file
cargo run --release -p sts2 --example fuzz --features coverage -- 2000   # plus a per-class coverage report
cargo run --release -p sts2 --example bench              # combat steps, clone cost, runs/s
cargo run -p sts2 --example coverage                     # content still unported (should be 0)
cargo test -p sts2 --features coverage --test coverage_sweep             # every class exercised or excepted
```

Golden data is regenerated with `cd oracle && dotnet run --project oracle.csproj -- ../crates/sts2-core/tests/golden`
(needs the decompiled reference sources, which are not part of this repository).
