# Core requests: relics-combat

Nothing is blocked: all 67 classes are ported and tested. The items below were composed inside the
package from public engine pieces; each would be safer as an engine helper (or is a table value to fix).

## 1. `power-type-by-id` — `PowerModel.GetTypeForAmount(decimal)` / `PowerModel.Type` without an instance

Class: `UnsettlingLamp` (`ModifyPowerAmountGivenMultiplicative`, `BeforePowerAmountChanged`).

C# passes the `PowerModel` to `ModifyPowerAmountGivenMultiplicative` and the relic calls
`power.GetTypeForAmount(amount)`. The Rust hook receives only `power: PowerId`, and `Type` is
only available as `PowerBehavior::power_type(g, PowerRef)`. The relic therefore:

- re-implements `GetTypeForAmount` locally (`type_for_amount(id, ty, amount)`), and
- for powers whose `def().base != PowerBase::None` calls `power_b(id).power_type(g, <dummy PowerRef>)`,
  relying on the `temporary_power!` implementation not looking at the instance; for every other power
  it uses `def().ty`.

Wanted (either):

```rust
// sts2_core::cmd::power
/// `PowerModel.GetTypeForAmount(customAmount)`; `Type` resolved without an instance.
pub fn type_for_amount(g: &Game, id: PowerId, amount: Dec) -> PowerType;
```

or pass the instance to the hooks: `modify_power_amount_given_{additive,multiplicative}(power: PowerRef, ...)`.

## 2. `temporary-inner-power` — `ITemporaryPower.InternallyAppliedPower`

Class: `UnsettlingLamp` (`HasDoubledTemporaryPowerSource`).

Derived in the relic from `PowerDef.base` (`TemporaryStrength -> StrengthPower`, `TemporaryDexterity ->
DexterityPower`, `TemporaryFocus -> FocusPower`). Wanted:

```rust
// sts2_core::shared::temporary
/// `ITemporaryPower.InternallyAppliedPower`, `None` if `id` is not a temporary power.
pub fn internally_applied_power(id: PowerId) -> Option<PowerId>;
```

## 3. `is-before-act3-treasure-chest` — `RelicModel.IsBeforeAct3TreasureChest(runState)`

Classes: `BookOfFiveRings`, `LuckyFysh` (`IsAllowed`); other relic packages will need it too.

Inlined as `total_floor < 41` (single player), reading `run::total_floor_of(g)` in a run and
`g.total_floor` in a sandbox. Wanted:

```rust
// sts2_core::run
/// `RelicModel.IsBeforeAct3TreasureChest(runState)`: `TotalFloor < 41` (38 in multiplayer).
pub fn is_before_act3_treasure_chest(g: &Game) -> bool;
```

## 4. Table value: `PowerDef.ty` of the negative `Temporary*Power` subclasses

`gen/tables.rs` lists `ty: PowerType::Buff` for `ManglePower`, `DarkShacklesPower`, `PiercingWailPower`,
`CrushUnderPower`, `EnfeeblingTouchPower`, `ShacklingPotionPower`, `MonarchsGazeStrengthDownPower`,
`DyingStarPower` (every `temporary_power!(.., .., false)`). In C# their `Type` is `Debuff`
(`TemporaryStrengthPower.Type => IsPositive ? Buff : Debuff`). `PowerBehavior::power_type` returns the
right value, so nothing in this package is wrong, but any code reading `def().ty` directly for these
ids gets `Buff`. Wanted: the generated `ty` to be `Debuff` for them (or `def().ty` made private to
`power_type`).
