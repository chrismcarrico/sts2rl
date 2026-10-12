# Notes: monsters-underdocks

All 52 classes are ported (22 monsters, 10 powers, 20 encounters). Tests: `crates/sts2/tests/pkg_monsters_underdocks.rs`.
Review: `port/review/content-monsters-ud-hive.md` (one LOW, `SuckPower`, fixed; its "Verdicts" list confirms every
item the porter had marked as unsure and the oddity list below).

## Instance state layout

| Class | Slot | C# field |
|---|---|---|
| `CorpseSlug` | `state[STARTER_MOVE_IDX]` (0) | `_starterMoveIdx` (encounter) |
| | `state[IS_RAVENOUS]` (2) | `_isRavenous` (written by `RavenousPower`) |
| `LagavulinMatriarch` | `state[IS_AWAKE]` (`sts2_core::shared::monsters::lagavulin_matriarch`) | `_isAwake` (also written by `AsleepPower`) |
| `PunchConstruct` | `state[STARTS_WITH_FAST_PUNCH]`, `state[STARTING_HP_REDUCTION]` | set by the spawning encounter |
| `Toadpole` | `state[IS_FRONT]` | `_isFront` (encounter) |
| `TwoTailedRat` | `state[STARTER_MOVE_INDEX_PLUS_ONE]` (0) | `_starterMoveIndex + 1` (encounter; 0 = the C# default -1) |
| | `state[2]`, `state[3]` | turns elapsed towards `_turnsUntilSummonable`, `_callForBackupCount` |
| `WaterfallGiant` | `state[0]`, `state[1]` | `_currentPressureGunDamage`, `_steamEruptionDamage` |
| | `state[IS_ABOUT_TO_BLOW]` (2) | `_isAboutToBlow` (written by `SteamEruptionPower`) |
| `HardenedShellPower` | `data[0]` | `Data.damageReceivedThisTurn` (an `i32`: only int `UnblockedDamage` is added) |
| `SkittishPower` | `data[0]` | `Data.hasGainedBlockThisTurn` |
| `ThieveryPower` | `data[GOLD]`, `target` | `DynamicVars.Gold` delta, `Target` |
| `GremlinMercNormal` | `encounter_state[GOLD_WAS_STOLEN]` | `_goldWasStolen` (written by `SurprisePower`) |

`TwoTailedRat` needs the `+1` encoding because `Spawn::with` slots default to 0 while the C# field defaults to -1
("start on the random branch"); a rat summoned by `CallForBackup` keeps that default.

## Cross-crate members

The powers crate cannot import the monsters crate, so where a power calls a monster member (or the reverse) the slot
number or state id is repeated as a local constant at the call site: `RavenousPower` (`SLUG_IS_RAVENOUS`),
`SteamEruptionPower` (`GIANT_IS_ABOUT_TO_BLOW`), `SurprisePower` (`THIEVERY_GOLD`, `ENCOUNTER_GOLD_WAS_STOLEN`),
`gremlin_merc.rs` (`THIEVERY_GOLD`). Stun moves: `LagavulinMatriarch.WakeUpMove` is registered in the monsters crate's
`helpers_monsters_underdocks::register`, `RavenousPower.StunnedMove` in the powers crate's.

## Dropped (presentation)

- `HeistPower`'s `MarkLootReturned` (run-history bookkeeping).
- `WaterfallGiant.ShouldDisappearFromDoom` (read only by `DoomPower.PlayVfx`; see the core request).

## Deliberate deviations and decisions

- `HeistPower.before_death`: the reward goes through `run::add_extra_reward` and is skipped in a sandbox combat
  (no run, hence no room).
- `TwoTailedRat.CallForBackup` `expect`s an encounter where the C# reads `CombatState.Encounter.Slots` without a null
  check; `CanSummon` is false without an encounter, so it is unreachable.
- RNG-driven move sequences (`FossilStalker`, `SludgeSpinner`, `TwoTailedRat`) are tested against values produced by
  this port plus the structural rules from the C#; neither the porter nor the reviewer had a C# run to compare exact
  seeds against (**unverified**; the graph structure and weights match the C#).

## C# oddities kept as they are

- `GremlinMerc`'s three damage values key off `AscensionLevel.ToughEnemies`, not `DeadlyEnemies`.
- `PhantasmalGardener`'s Bite, Lash and Flail repeat are `GetValueIfAscension(..., x, x)` (same value twice).
- `TwoTailedRat.CallForBackup` takes the *last* free slot, while `CanSummon` checks the *first* free one.
- `HardenedShellPower.BeforeSideTurnStart` resets on every side's turn start, so 20 HP can be lost in the
  player's turn and another 20 during the enemy turn.
- `Toadpole.SpikeSpit` applies `-2` Thorns before attacking.
- `GasBomb`'s single move has no follow-up state in the C# either.
