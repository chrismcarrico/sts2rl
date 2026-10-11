# Notes: ironclad

126 files (109 ported in this pass): 102 done, 7 blocked (see `port/core_requests/ironclad.md`).

## Blocked (partial behaviour is live; `ported()` still returns false)

| File | Missing | What it does meanwhile |
|---|---|---|
| `crimson_mantle.rs`, `inferno.rs` (cards) | `power.IncrementSelfDamage()` | apply the power; self-damage stays 0 |
| `rupture_power.rs` | `Dictionary<CardModel,int>` | Strength applied at once instead of after the card play |
| `unmovable_power.rs` | `BlockGainedEntry.CardPlay` | compares the card instead of the play |
| `hellraiser_power.rs` | `Creature.HpDisplay.IsInfinite()` | never applies the 9-per-turn cap |
| `thrash.rs` | decimal card field | `ExtraDamage` not recorded, `AfterDowngraded` missing |
| `ashwater.rs` | potion handle in `on_use` | placeholder `PotionRef` as the choice source |

## Dropped (presentation)

- `HellraiserPower.BeforeAttack` (`// DROPPED(BeforeAttack)`): only swaps hit VFX; with it `Data.autoPlayingCards`
  and `Data.showedCapReachedMessage` (gates a `ThinkCmd` bubble).
- `NoEnergyGainPower.AfterModifyingEnergyGain` (`// DROPPED(AfterModifyingEnergyGain)`): only `Flash()`.
- `BarricadePower.AfterApplied`, `GuardedPower.AfterApplied`: only fill a `StringVar` (applier name) for hover text.
- `Conflagration` / `Stomp`: the `HittableEnemies` loop only spawns VFX. `PerfectedStrike`: the
  `Calculate(target) > 12m` test only picks the hit VFX. `FiendFire.BeforeDamage`: VFX scale only.
- `RedSkull`: `Status = RelicStatus...`. `ShouldGlowGoldInternal` everywhere, `OnEnqueuePlayVfx` (`Hellraiser`, `Pyre`).

## Decisions and places I was unsure

- **`player == Owner.Player` in powers** (`CrimsonMantlePower`, `InfernoPower`, `JugglingPower`, `NoEnergyGainPower`,
  `PyrePower`, `RagePower`, `StampedePower`): ported as `creature(me.owner).is_player`, following `no_draw_power.rs`
  (on a monster `Owner.Player` is null, so the C# comparison is false). `card.Owner.Creature == Owner` is ported
  as `player_creature() == me.owner`.
- **`CrimsonMantlePower` / `InfernoPower` `SelfDamage`**: a per-instance power var in C#; stored in `data[0]`
  and added to the canonical base (0). Stacking the power keeps one instance, so one slot is enough.
- **`Rampage._extraDamageFromPlays`** is a decimal stored in an `i32` slot; exact because `Increase` is 5 or 9.
- **`DrumOfBattle`**: `CombatState != null` ported as `cx.in_combat()`; `GeneratePlayCount` composed from public
  engine pieces (core request filed for a named helper).
- **`Stomp.AfterCardEnteredCombat`** relies on the engine dispatching that hook to the entering card itself
  (covered by a test). Clones skip it but inherit the original's cost modifiers through the clone.
- **`Thrash`**: `DynamicVars.ContainsKey(..)` ported as `var_index(..).is_some()`; the `Log.Warn` branch leaves 0.
- **`Feed`**: `MaxHp.IntValue` passed as a decimal; `ShouldOwnerDeathTriggerFatal` read through `power_b(..)`.
- **`GuardedPower`, `TankPower.AfterApplied`**: multiplayer-only in practice but ported literally.
  `DemonicShield`, `Tank` (cards) are empty: `MultiplayerOnly`.
- **`CrueltyPower`, `PaperPhrog`**: no hooks; their `ModifyVulnerableMultiplier` lives in `sts2_core::shared::multipliers`.
- **`BloodPotion` / `SoldiersStew`**: `AssertValidForTargetedPotion(target)` ported as `expect`.

## C# behaviour that looks odd and is preserved

- `Dominate` declares `StrengthPerVulnerable` (1) but never reads it: Strength gained = the target's Vulnerable.
- `Stomp.BeforeCardPlayed` fires for Stomp itself and once per play of a replayed attack; the entry discount counts
  *finished* plays while the running discount counts *started* plays.
- `FlameBarrierPower` retaliates on fully blocked hits and whenever its owner is hit by a powered attack with a
  dealer (including on the owner's own turn); it is removed at the end of the *other* side's turn.
- `Feed` evaluates `ShouldOwnerDeathTriggerFatal` before the attack, not at the kill.
- `HowlFromBeyond` in the exhaust pile auto-plays at every turn end and then lands in the discard pile.
- `HellraiserPower`: `HittableEnemies.All(IsInfinite)` is vacuously true with no hittable enemies.
- `Thrash` runs `Hook.ModifyDamage` with a null target and `ValueProp.Move` whatever the absorbed card's props are
  (Strength and Weak count, Vulnerable never does), and the result may be fractional.
- `TankPower` doubles damage taken by its owner; `UnmovablePower` skips cards owned by other players only.
- `RupturePower.AfterCardPlayed` applies Strength even when the accumulated value is 0.
- `SoldiersStew` only touches cards currently in a combat pile (cards generated later are unaffected).
- `DemonTongue._triggeredThisTurn` is never reset at combat end, only at the next player turn start.
- `AggressionPower` shuffles *all* attacks in the discard pile (n-1 RNG draws) even when it takes one.
