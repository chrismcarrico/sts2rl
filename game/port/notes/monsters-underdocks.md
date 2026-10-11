# Notes: monsters-underdocks

52 classes: 22 monsters, 10 powers, 20 encounters. All done, none blocked.
Tests: `crates/sts2/tests/pkg_monsters_underdocks.rs`.

## Instance state layout

| Class | Slot | C# field |
|---|---|---|
| `CorpseSlug` | `state[0]` | `_starterMoveIdx` (encounter) |
| | `state[2]` | `_isRavenous` (written by `RavenousPower`; animator only) |
| `FatGremlin`, `SneakyGremlin` | `state[0]` | `_isAwake` (animator only) |
| `GasBomb` | `state[0]` | `_hasExploded` (animator only) |
| `LagavulinMatriarch` | `state[0]` | `_isAwake` (also written by `AsleepPower`) |
| `PhantasmalGardener` | `state[0]` | `_enlargeTriggers` (visual scale only) |
| `PunchConstruct` | `state[0]`, `state[1]` | `_startsWithFastPunch`, `_startingHpReduction` (spawner) |
| `SoulFysh` | `state[0]` | `_isInvisible` (animator only) |
| `Toadpole` | `state[0]` | `_isFront` (encounter) |
| `TwoTailedRat` | `state[0]` | `_starterMoveIndex + 1` (encounter; 0 = the C# default -1) |
| | `state[2]` | number of `TurnsUntilSummonable--` so far (`_turnsUntilSummonable = 2 - this`) |
| | `state[3]` | `_callForBackupCount` |
| `WaterfallGiant` | `state[0]` | `_currentPressureGunDamage` |
| | `state[1]` | `_steamEruptionDamage` |
| | `state[2]` | `_isAboutToBlow` (written by `SteamEruptionPower`) |
| `HardenedShellPower` | `data[0]` | `Data.damageReceivedThisTurn` |
| `SkittishPower` | `data[0]` | `Data.hasGainedBlockThisTurn` |
| `ThieveryPower` | `data[0]`, `target` | `DynamicVars.Gold` delta over the canonical 0, `Target` |
| `HeistPower` | `target` | `Target` |
| `GremlinMercNormal` | `encounter_state[0]` | `_goldWasStolen` |

`TwoTailedRat` needs the `+1` encoding because `Spawn::with` slots default to 0 while the C# field
defaults to -1 ("start on the random branch"); a rat summoned by `CallForBackup` keeps that default.

## Methods of one content class called from another crate

Content crates cannot call each other, so these public C# methods were inlined at their only call site,
using engine commands only, with the callee's slots documented on both sides:

- `ThieveryPower.Steal()` -> `gremlin_merc.rs::steal` (the three Merc moves are its only callers).
- `WaterfallGiant.TriggerAboutToBlowState()` -> body of `SteamEruptionPower::after_death` (only caller).
- `LagavulinMatriarch.WakeUpMove` -> registered as stun move `"LagavulinMatriarch.WakeUpMove"` in the
  monsters crate helper; `AsleepPower` installs it by name. The direct call in
  `AsleepPower.AfterSideTurnEnd` (`WakeUpMove(Array.Empty)`) only sets `IsAwake`, done inline.
- `RavenousPower.StunnedMove` -> registered as `"RavenousPower.StunnedMove"` in the powers crate helper.
- `GremlinMercNormal.MarkGoldStolen()` -> `SurprisePower` writes `encounter_state[0]`.
- `TerrorEel.TerrorState.StateId` -> the literal `"TERROR_MOVE"` in `ShriekPower`.
- `CorpseSlug.IsRavenous`, `LagavulinMatriarch.IsAwake` setters -> direct slot writes.

If the lead prefers these in `sts2_core::shared`, they are small and self-contained.

## Dropped (presentation)

- `LagavulinMatriarch`: `AfterDamageReceived`, `AfterDeath` (sleep VFX, eye animation tracks),
  `_isShellAwake`, `_sleepingVfx`.
- `SoulFysh`: `AfterDeath`, `AfterCardChangedPilesLate` (music parameters).
- `WaterfallGiant`: `AfterDeath`, `BeforeRemovedFromRoom`, `StopAmbientSfx` (music / SFX loop);
  `ShouldDisappearFromDoom` (read only by `DoomPower.PlayVfx`); `_pressureBuildupIdx`,
  `IncrementBuildUpAnimationTrack` (its `TestMode.IsOff` branch only advances an index that selects an
  animation track and `ShouldFadeAfterDeath`), `ShouldFadeAfterDeath`.
- `CalcifiedCultist` / `DampCultist`: `_attackSfxStrength`, `PlayAttackSfx` (`BeforeDamage` SFX callback).
- `GremlinMerc`: `_hasSpoken` (one-time banter).
- `PhantasmalGardener`: `CurrentScale`.
- `HardenedShellPower.AfterModifyingHpLostBeforeOsty` (Flash), `SkittishPower.GetScaledAmountForMultiplayer`
  (factor 1 in single player), `HeistPower`'s `MarkLootReturned` and `PlayerCmd.LoseGold`'s
  `GoldLossType.Stolen` (run-history counters).
- All `SetupSkins`, animators, SFX/VFX/banter, bestiary overrides.

Kept although only an animator reads them (cheap, and they make the move bodies testable):
`_isAwake`, `_hasExploded`, `_isInvisible`, `_isRavenous`, `_enlargeTriggers`, `_isAboutToBlow`.

## Unsure / worth a second look

- `SuckPower` prunes a copy of the attack results; the C# mutates `command.Results` (core request 1).
- `LivingFog._bloatAmount` is 1 and its setter has no caller anywhere in the decompiled source, so it is a
  constant here.
- `HeistPower.BeforeDeath`: the reward goes to `run.extra_rewards` (the combat room's extra rewards) and is
  skipped in a sandbox combat (no run, hence no room).
- `HardenedShellPower.damageReceivedThisTurn` is a `decimal` in C# but only ever receives int
  `UnblockedDamage`; stored as `i32`.
- `GasBomb`'s single move has no follow-up state in the C# either. If something prevented its
  `CreatureCmd.Kill` (nothing in this package does), the next roll would throw in C# and panics here.
- `TwoTailedRat.CallForBackup` reads `CombatState.Encounter.Slots` without a null check (C# would throw
  without an encounter); here it `expect`s. `CanSummon` is false without an encounter, so it is unreachable.
- `PhantasmalGardener` compares `Creature.SlotName` with literals. The engine stores a slot *index* into the
  encounter's slot list, so the name is looked up through `EncounterDef::slots`; a gardener spawned outside
  an encounter with those slot names matches no branch and the conditional state panics (C# throws too).
- RNG-driven sequences (`FossilStalker`, `SludgeSpinner`, `TwoTailedRat`) are checked against values produced
  by this port plus the structural rules from the C# (repeat limits, cooldown, use-once, weights that depend
  on `CanSummon`); there was no C# run to compare the exact seeds against.

## C# oddities kept as they are

- `GremlinMerc`'s three damage values key off `AscensionLevel.ToughEnemies`, not `DeadlyEnemies`.
- `PhantasmalGardener`'s Bite, Lash and Flail repeat are `GetValueIfAscension(..., x, x)` (same value twice).
- `TwoTailedRat.CallForBackup` takes the *last* free slot, while `CanSummon` checks the *first* free one.
- `HardenedShellPower.BeforeSideTurnStart` resets on every side's turn start, so 20 HP can be lost in the
  player's turn and another 20 during the enemy turn.
- `Toadpole.SpikeSpit` applies `-2` Thorns before attacking.
- `CorpseSlug.devourEndTrigger` is spelled `"DevourEndkTrigger"` (animation only).

## Powers owned by other packages

These monsters apply Ritual, Plating, Minion, Artifact, Intangible, Thorns, Vigor, Smoggy and add Dazed /
Beckon cards. The tests assert the amounts applied and read Strength / Vigor before each move instead of
assuming what those powers do, so they hold before and after those classes are ported.
