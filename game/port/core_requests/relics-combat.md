# Core requests: relics-combat

Nothing is blocked. Closed: `PowerCmd::type_for_amount` / `type_for_amount_of`, `run::is_before_act3_treasure_chest`,
and the generated `PowerDef.ty` of the negative `Temporary*Power` subclasses (now `Debuff`).

## Open (convenience; `UnsettlingLamp` is exact for today's content)

- **`power-type-by-id`**: the `modify_power_amount_given_multiplicative` hook passes a `PowerId`, not the instance the
  C# `ModifyPowerAmountGivenMultiplicative` receives. `UnsettlingLamp` uses `def().ty` for ordinary powers and, for the
  `Temporary*Power` families, calls `power_b(id).power_type(g, <dummy PowerRef>)`, relying on the `temporary_power!`
  implementation not looking at the instance.
- **`temporary-inner-power`**: `ITemporaryPower.InternallyAppliedPower` is derived inside `unsettling_lamp.rs`
  (`internally_applied_power`, from `PowerDef::base`); `sts2_core::shared::temporary` has no such function.
