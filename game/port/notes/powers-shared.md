# Notes: powers-shared

All classes are ported. Tests: `crates/sts2/tests/pkg_powers_shared.rs`. Review:
`port/review/content-powers-overgrowth.md` (3 LOW, unreachable null-dereference paths the port skips; its "Verdicts"
table confirms every item the porter had marked as unsure and the oddity list below).

## Slots other classes may use

- `IllusionPower`: `data[IS_REVIVING]` (`IsReviving`), `data[FOLLOW_UP_STATE]` (`FollowUpStateId`, state index + 1; 0 = null).
  Its dynamically built `REVIVE_MOVE` state is the registered move `"IllusionPower.ReviveMove"`
  (`helpers_powers_shared::register`), installed with `monster::set_revive_move_immediate`.
- `SwipePower`: `card` = `StolenCard`, `target` = `Target` (filled by `shared::swipe::steal`).
- `SandpitPower`: `target` = `Target` (must be set by the applying monster; `after_removed` `expect`s it).
- `VigorPower`: `data[0]` = `commandToModify` as `AttackCommand::serial()` (0 = null), `data[1]` = `amountWhenAttackStarted`,
  `card` = the command's source card.

## Dropped (presentation / multiplayer)

- `IntangiblePower.AfterModifyingHpLostAfterOsty`, `AfterModifyingDamageAmount`: only `Flash()`.
- `IllusionPower.AfterCombatEnd`: only an animation trigger.
- `SwipePower`: `SetCustomDescriptionEncounterSource`, `MarkLootReturned` (reward text, run history).
- `SandpitPower` uses the test branch, as listed in `port/testmode_decisions.md`.
- `ArtifactPower`: `canonicalPower.IsVisible` is always true (no class overrides `IsVisibleInternal`), so the check is dropped.

## Deliberate deviations (all where the C# would throw; review L1-L3)

- `HexPower`, `RingingPower`, `TangledPower`: `Owner.Player.PlayerCombatState.AllCards` on a non-player owner throws in
  C#; the port skips the loop.
- `LeadershipPower.ModifyDamageAdditive` dereferences `dealer.Side` without a null check; the port returns 0 for a
  null dealer.
- `SandpitPower.after_removed` unwraps `Target` before the `oldOwner.IsDead` short-circuit, so it panics where the C#
  would return early for a dead owner with no `Target`.
- `GravityPower` / `StranglePower`: `Dictionary.Add` on a duplicate key throws in C#; the port asserts.

## C# behaviour that looks odd and is preserved

- `VigorPower.commandToModify` is never cleared: if Vigor is gained while the recorded attack is executing, the
  leftover Vigor only ever applies to the recorded card and is never consumed.
- `DieForYouPower.ShouldAllowHitting` answers for every creature, not just its owner.
- `IllusionPower.should_power_be_removed_on_death` answers for every dying creature's powers: while any Illusion is in
  combat, buffs are never removed on death and non-temporary debuffs are (`ITemporaryPower` is `def().base != PowerBase::None`).
- `RitualPower.AfterApplied` runs only when the power is first attached, so re-applying Ritual does not skip another turn.
- `MagicBombPower` deals its damage with the *owner* as dealer.
- `ThornsPower` retaliates before the hit lands (`BeforeDamageReceived`), also on fully blocked hits.
