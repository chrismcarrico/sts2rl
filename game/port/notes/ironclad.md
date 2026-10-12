# Notes: ironclad

All 126 classes are ported. Tests: `crates/sts2/tests/pkg_ironclad.rs`. Review: `port/review/content-ironclad.md`
(no findings; its "Verdicts" table confirms every item the porter had marked as unsure and the oddity list below).

## Where per-instance state lives

- `CrimsonMantlePower` / `InfernoPower` `SelfDamage` (a per-instance power var in C#): `data[SELF_DAMAGE]`, added to the
  canonical base (0). The cards `CrimsonMantle` / `Inferno` do `IncrementSelfDamage()` by writing `data[0] += 1` on the
  power returned by `PowerCmd::apply`.
- `RupturePower.Data.playedCards`: `PowerInst::cards` (asserts on a duplicate key, as `Dictionary.Add` throws).
- `Thrash.ExtraDamage`: `CardInst::dec_state` (it can be fractional).
- `Rampage._extraDamageFromPlays`: `state[0]`, an `i32`; exact because `Increase` is 5 or 9.
- `HellraiserPower.Data.infiniteAutoPlaysThisTurn`: `data[0]`.

## Dropped (presentation)

- `HellraiserPower.BeforeAttack` (`// DROPPED(BeforeAttack)`): only swaps hit VFX.
- `NoEnergyGainPower.AfterModifyingEnergyGain`: only `Flash()`.

## Decisions

- `DrumOfBattle`: `CombatState != null` is `cx.in_combat()`; `GeneratePlayCount` is written out in the card (see the core request).
- `UnmovablePower` compares `HistoryKind::BlockGained { play }` with the current play's `serial` (`e.CardPlay != cardPlay`).
- `Thrash`: `DynamicVars.ContainsKey(..)` is `var_index(..).is_some()`.
- `CrueltyPower`, `PaperPhrog`: their `ModifyVulnerableMultiplier` lives in `sts2_core::shared::multipliers`.
- `DemonicShield`, `Tank` (cards) are `MultiplayerOnly`.

## C# behaviour that looks odd and is preserved

- `Dominate` declares `StrengthPerVulnerable` (1) but never reads it: Strength gained = the target's Vulnerable.
- `Stomp.BeforeCardPlayed` fires for Stomp itself and once per play of a replayed attack; the entry discount counts
  *finished* plays while the running discount counts *started* plays.
- `FlameBarrierPower` retaliates on fully blocked hits and whenever its owner is hit by a powered attack with a
  dealer (including on the owner's own turn); it is removed at the end of the *other* side's turn.
- `Feed` evaluates `ShouldOwnerDeathTriggerFatal` before the attack, not at the kill.
- `HowlFromBeyond` in the exhaust pile auto-plays at every turn end and then lands in the discard pile.
- `HellraiserPower`: `HittableEnemies.All(IsInfinite)` is vacuously true with no hittable enemies.
- `Thrash` runs `hook::modify_damage` with a null target and `ValueProp::MOVE` whatever the absorbed card's props are
  (Strength and Weak count, Vulnerable never does), and the result may be fractional.
- `TankPower` doubles damage taken by its owner; `UnmovablePower` skips cards owned by other players only.
- `RupturePower.after_card_played` applies Strength even when the accumulated value is 0.
- `SoldiersStew` only touches cards currently in a combat pile (cards generated later are unaffected).
- `DemonTongue._triggeredThisTurn` is never reset at combat end, only at the next player turn start.
- `AggressionPower` shuffles *all* attacks in the discard pile even when it takes one.
