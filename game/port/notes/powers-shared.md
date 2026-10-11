# Notes: powers-shared

33 files ported in this pass: 31 done, 2 blocked (`IllusionPower`, `SwipePower`; see `port/core_requests/powers-shared.md`).
Tests: `crates/sts2/tests/pkg_powers_shared.rs`.

## Blocked (partial behaviour is live; `ported()` returns false)

| File | Missing | What it does meanwhile |
|---|---|---|
| `illusion_power.rs` | injecting a move state at run time (`REVIVE_MOVE`) | reuses the stun slots of `MonsterInst`: same follow-up and must-perform-once rules, but the intent reads as Stun instead of Heal |
| `swipe_power.rs` | `SwipePower.Steal` in `shared`; a deck removal that does not free the card | `BeforeDeath` works against `PowerInst::card` / `target` if something fills them |

## Slots other classes may use

- `IllusionPower`: `data[IS_REVIVING]` (`IsReviving`), `data[FOLLOW_UP_STATE]` (`FollowUpStateId`, state index + 1; 0 = null).
- `SwipePower`: `card` = `StolenCard`, `target` = `Target`.
- `SandpitPower`: `target` = `Target` (must be set by the applying monster; `AfterRemoved` panics without it, as the C# would throw).

## Dropped (presentation / multiplayer)

- `GetScaledAmountForMultiplayer`, `ShouldScaleInMultiplayer` (`ArtifactPower`, `BufferPower`, `PlatingPower`): identity with one player.
- `PlatingPower.AfterApplied`: sets `Decrement` to the player count for enemy owners; that is 1, the canonical value, so the canonical var is read.
- `IntangiblePower.AfterModifyingHpLostAfterOsty`, `AfterModifyingDamageAmount`: only `Flash()`.
- `IllusionPower.AfterCombatEnd`: only an animation trigger. The Parafright SFX in `ReviveMove`.
- `ShrinkPower.AfterApplied` / `AfterRemoved`: node scaling and the `ApplierName` string var. Its dynamic `StackType`
  (Single while the amount is negative) only affects display; the table says Counter.
- `SandpitPower`: test branch per `testmode_decisions.md`; `AfterApplied`, `AfterPowerAmountChanged`,
  `AfterCreatureAddedToCombat`, `AfterOstyRevived`, `BeforeSideTurnEnd` and `UpdateCreaturePositions` are no-ops there.
- `SwipePower`: `SetCustomDescriptionEncounterSource`, `MarkLootReturned` / `MarkLootStolen` (reward text, run history).
- `ConfusedPower.TestEnergyCostOverride` (test-only override; default -1).

## Decisions and places I was unsure

- **`player == Owner.Player` / `card.Owner == Owner.Player`** are ported as `creature(me.owner).is_player`;
  `card.Owner.Creature == Owner` as `player_creature() == me.owner` (as in the ironclad package).
- **`Owner.Player.PlayerCombatState.AllCards` on a non-player owner** (`HexPower`, `RingingPower`, `TangledPower`
  `AfterApplied`/`AfterRemoved`) throws in C#; the port skips the loop instead of panicking.
- **`LeadershipPower.ModifyDamageAdditive`** dereferences `dealer.Side` without a null check; with a null dealer the
  C# would throw. The port returns 0 for a null dealer.
- **`ArtifactPower`**: `canonicalPower.IsVisible` is always true (no class overrides `IsVisibleInternal`, and a canonical
  power has no `Target`), so the check is dropped. `GetTypeForAmount` is computed from the power table, which means
  `Temporary*` powers use the table's `ty`.
- **`VigorPower`**: see the core request note on `AttackCommand` identity. `commandToModify` is never cleared in C#; if
  Vigor is gained while the recorded attack is executing, the leftover Vigor only ever applies to the recorded card and
  is never consumed. That behaviour is preserved and tested.
- **`GravityPower` / `StranglePower`**: `Dictionary.Add` on a duplicate key throws in C#; the port asserts.
- **`DieForYouPower.ShouldAllowHitting`** returns `creature.IsAlive` for *every* creature, not just its owner (literal).
- **`IllusionPower.ShouldPowerBeRemovedOnDeath`** answers for every dying creature's powers, not just its owner's
  (literal): while any Illusion is in combat, buffs are never removed on death and non-temporary debuffs are.
  `power is ITemporaryPower` is `def().base != PowerBase::None`.
- **`ChainsOfBindingPower`**: `CardAfflictedEntry.Actor == Owner` relies on the engine recording the player as the actor.
- **`SandpitPower.AllAffectedCreatures`**: `Target.Pets` is `combat().pets`.
- **`SwipePower.BeforeDeath`** only adds the reward when a run exists (sandbox combats have no `RunState`).
- `FanOfKnivesPower`, `SeekingEdgePower`, `ParryPower` have no behaviour of their own in C#.

## C# behaviour that looks odd and is preserved

- `RitualPower.AfterApplied` runs only when the power is first attached, so re-applying Ritual to an enemy that already
  has it does not skip another turn.
- `PlatingPower` on an enemy gains block at its turn end but never before the player's first turn unless it was present
  at round 1's `BeforeSideTurnStart`.
- `SmoggyPower.ShouldPlay` blocks Smog cards even through auto-play; the power itself is never removed.
- `MagicBombPower` deals its damage with the *owner* as dealer, so a dead owner takes none (`CreatureCmd.Damage` guard).
- `ThornsPower` retaliates before the hit lands (`BeforeDamageReceived`), also on fully blocked hits.
