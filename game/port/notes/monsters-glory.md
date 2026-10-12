# Notes: monsters-glory

All 56 classes are ported (25 monsters, 18 encounters, 13 powers). Tests: `crates/sts2/tests/pkg_monsters_glory.rs`.
Review: `port/review/content-glory-misc.md` (no findings; its "Verdicts" table confirms every item the porter had
marked as unsure).

## Slots other classes use

| Class | Slot | Meaning | Written by |
|---|---|---|---|
| `Axebot` | `state[HAS_STOCK_OVERRIDE]`, `state[STOCK_OVERRIDE_AMOUNT]` | `_stockOverrideAmount` (has value, value) | `StockPower` on the respawned Axebot |
| `ScrollOfBiting` | `state[STARTER_MOVE_IDX]` | `StarterMoveIdx` | its encounters |
| `TestSubject` | `state[RESPAWNS]`; move id `RESPAWN_MOVE` | `_respawns`; `DeadState` | itself; `AdaptablePower` (`TriggerDeadState()`) |
| `Aeonglass` | `state[WITHER_UPGRADE_COUNT]` | `WitherUpgradeCount` | itself |
| `Fabricator` | `state[0]` | `_lastSpawned` | itself |
| `Queen` / `FrogKnight` | `state[0]` | `_hasAmalgamDied` / `_hasBeetleCharged` | themselves |
| `AdaptablePower` | `data[IS_REVIVING]` | `Data.isReviving` | `TestSubject.RespawnMove` clears it (`DoRevive()`) |
| `DampenPower` | `data[0..4]` | `Data.casters` as a bit set over creature handles (`sts2_core::shared::dampen`) | `MagiKnight.DampenMove` (`add_caster`) |
| `NemesisPower` | `data[0]` | `_shouldApplyIntangible` | itself |
| `PossessStrengthPower` / `PossessSpeedPower` | `data[HAS_ENTRY]`, `data[STOLEN]` | whether the dictionary has the player's entry, and its value | themselves |
| `WitheringPresencePower` | `data[CARDS_LEFT_DELTA]`; `target` is `Target` | `DynamicVars["CardsLeft"]` as a delta | itself; `Aeonglass` sets `target` |

## Dropped (presentation)

- `Aeonglass.AfterDeath`, `TestSubject.AfterDeath` (`// DROPPED(AfterDeath)`): music / sprite colour; `TestSubject`'s
  `PowerApplied/PowerRemoved` handlers.
- `TestSubject.TriggerDeadState`: `RunState.ExtraFields.TestSubjectKills++` (feeds the monster's title only).
- `TestSubject.ShouldDisappearFromDoom` (`Respawns >= 2`): only read by `DoomPower.PlayVfx` (see the core request).

## Deliberate deviations and decisions

- **`PossessStrengthPower` / `PossessSpeedPower`**: `Dictionary<Creature, decimal>` keyed by player creatures becomes
  "has entry" + an `i32`; the hook's `Dec` amount is truncated when recorded. Every amount that reaches the hook today
  is a whole number (review: the caveat is real but unreachable).
- **`Fabricator.SpawnBot` without an encounter**: the C# dereferences `CombatState.Encounter` (null in a bare combat,
  which the game never creates); the port passes the engine's empty slot.
- **`Queen.after_added_to_room`** panics (`expect`) without a `TorchHeadAmalgam`, as the C# `First` throws; a Queen can
  only appear in `QueenBoss`.
- **`WitheringPresencePower`**: `cardPlay.Card.Owner == Target.Player` is "the power's target is the player creature".
  An unset `Target` would be a null dereference in C#; the port `expect`s it.
- **`DampenPower.after_removed`** re-upgrades through `CardCmd::upgrade`, which does nothing once the combat is ending
  (as in C#): when the last caster is also the last enemy the combat copies stay downgraded.
- **`Fabricator.aggroSpawns` / `defenseSpawns`** (`HashSet`s enumerated in insertion order) are the arrays
  `AGGRO_SPAWNS` / `DEFENSE_SPAWNS`. `_lastSpawned` is shared by both categories.

## C# behaviour that looks odd and is preserved

- `Queen.AfterDeath` has no `wasRemovalPrevented` check: any death event of an amalgam while the Queen lives sets `HasAmalgamDied`.
- `AdaptablePower` / `PainfulStabsPower` keep their owner's body in the room when it dies.
- `NemesisPower` toggles at the end of every side turn its owner takes part in, including the enemy turn it is applied in.
- `SlimedBerserker.LeechingHugMove` applies Weak with a null applier.
- `KnightsElite` passes slot names but declares no `Slots`.
- `Axebot.BootUpMove` gives `BootUpStrGain * (2 - StockAmount)` Strength: 0 for a fresh Axebot.
- `TestSubject`'s `MULTI_CLAW_MOVE` follows itself for ever; the hit count grows by one per use.
- `LivingShield` rolls its next move while the turret still lives, so it slams once more after the turret dies.
- `FrogKnight` compares against `MaxHp / 2` with integer division: exactly half is not "below half".
