# Core requests: necrobinder

Nothing in the package is blocked. Every entry below is a place where a class had to call a *method of another
content class* (or an engine member with no Rust counterpart) and I composed it from public engine pieces inside
the package's `helpers_necrobinder.rs` instead. Each should become one named function in `sts2-core` so the
logic exists once. Most important first.

## 1. `shared-doom-kill`: `DoomPower.DoomKill` / `DoomPower.GetDoomedCreatures` / `IsOwnerDoomed`

C#: `await DoomPower.DoomKill(DoomPower.GetDoomedCreatures(CombatState.HittableEnemies));` in `EndOfDays` (card);
the same two statics are used by `DoomPower.BeforeSideTurnEnd` itself.
Classes: `EndOfDays` (cards crate), `DoomPower` (powers crate). Any future caller (none in v0.107.1).

The body exists twice today: `sts2-content-powers/src/doom_power.rs` (`doom_kill`, `get_doomed_creatures`,
`is_owner_doomed`) and a copy in `sts2-content-cards-necrobinder/src/helpers_necrobinder.rs`.

Wanted, in `sts2_core::shared::doom`:

```rust
/// `DoomPower.IsOwnerDoomed()`: `Owner.CurrentHp <= Amount`
pub fn is_owner_doomed(g: &Game, p: PowerRef) -> bool;
/// `DoomPower.GetDoomedCreatures(creatures)`
pub fn get_doomed_creatures(g: &Game, creatures: &[CreatureId]) -> Vec<CreatureId>;
/// `DoomPower.DoomKill(creatures)`: `CreatureCmd.Kill` each, then `Hook.AfterDiedToDoom(creatures)` once.
pub fn doom_kill(cx: &mut Cx, creatures: &[CreatureId]) -> R;
```

`PlayVfx` is presentation, including `Monster.OnDieToDoom()` (only `TorchHeadAmalgam` overrides it, to hide nodes)
and the `ShouldDisappearFromDoom` test, so `MonsterBehavior::on_die_to_doom` / `should_disappear_from_doom` have no
gameplay caller.

## 2. `shared-reattach-do-reattach`: `ReattachPower.DoReattach()`

C#: `await Creature.GetPower<ReattachPower>().DoReattach();` in `DecimillipedeSegment.ReattachMove`
(monster, another package and another crate).
Classes: `DecimillipedeSegmentFront/Middle/Back` (callers), `ReattachPower` (owner, ported here).

`reattach_power.rs` exports `pub fn do_reattach(cx, me) -> R` and `pub const IS_REVIVING: usize = 0` (`Data.isReviving`
in `data[0]`), but the monsters crate cannot reach it. Wanted, in `sts2_core::shared::reattach`:

```rust
pub const IS_REVIVING: usize = 0;
/// `ReattachPower.DoReattach()`: unless every other segment is dead, clear `isReviving` and `Heal(Owner, Amount)`.
pub fn do_reattach(cx: &mut Cx, power: PowerRef) -> R;
```

Also for that monster's porter: `ReattachPower.AfterDeath` calls `SetMoveImmediate(segment.DeadState)`; the power
looks the state up by id `"DEAD_MOVE"` in the segment's graph and silently skips it while the segments are stubs.

## 3. `shared-soul-create`: `Soul.Create` / `Soul.CreateInHand`

C#: `Soul.Create(Owner, n, CombatState)` (`combatState.CreateCard<Soul>(owner)` n times) and `Soul.CreateInHand`.
Classes: `CaptureSpirit`, `Dirge`, `GlimpseBeyond`, `GraveWarden`, `Reave`, `Severance` (cards), `PotOfGhouls` (potion).
Composed locally as `helpers_necrobinder::soul_create(g, n)` (cards crate) and inline in `pot_of_ghouls.rs`.

Wanted: `sts2_core::shared::soul::create(g: &mut Game, amount: i32) -> Vec<CardUid>` and
`create_in_hand(cx: &mut Cx, amount: i32) -> R<Vec<CardUid>>`.

## 4. `power-get-type-for-amount`: `PowerModel.GetTypeForAmount` / `TypeForCurrentAmount`

Classes: `Misery` (card), `SleightOfFleshPower` (power). Duplicated in both crates' helpers.
Wanted: `PowerCmd::type_for_amount(g: &Game, p: PowerRef, amount: Dec) -> PowerType` (uses `power_b(id).power_type`,
`def().stack`, `def().allow_negative`).

## 5. `power-clone-instance`: `PowerModel.ClonePreservingMutability()` + `PowerCmd.Apply(PowerModel, ...)` on the clone

Class: `Misery`. The C# memberwise-clones each debuff of the target (keeping `_amount`, `Applier`, `Target`,
`_skipNextDurationTick`, `AmountOnTurnStart` and any plain fields; `DynamicVars` deep-copied; `_internalData`
re-initialised; `Owner` cleared) and applies the clone to another creature.
Wanted: `PowerCmd::clone_instance(g: &mut Game, p: &PowerInst, new_owner: CreatureId) -> PowerRef` that defines
which of `data` / `card` / `cards` survive (they hold both `InitInternalData` state, which must reset, and plain
fields / per-instance var deltas, which must copy; the engine cannot tell them apart today).
Current behaviour: `new_instance` + copy of `applier`, `target`, `skip_next_duration_tick`, `amount_on_turn_start`;
`data`, `card`, `cards` start empty.

## 6. `combat-room-add-extra-reward`: `CombatRoom.AddExtraReward(player, reward)`

Class: `ForbiddenGrimoirePower` (`AfterCombatEnd`). Today the power writes the run state directly
(`helpers_necrobinder::add_extra_reward` in the powers crate): `AfterCombat::Event { extra_rewards }` if the combat
was started by an event, else `Run::extra_rewards`.
Wanted: `sts2_core::run::add_extra_reward(g: &mut Game, reward: Reward)` (no-op outside a run), and `Reward` in the prelude.

## 7. `gen-the-scythe-damage-base`: generated table has `Damage = 0` for `TheScythe`

C#: `new DamageVar(CurrentDamage, ValueProp.Move)` with `_currentDamage = 13`. The scaffold could not evaluate the
property, so `CardDef` for `TheScythe` has base 0. `the_scythe.rs` sets 13 in `after_created` (and again in
`after_downgraded`), so play is correct, but anything reading `CardId::TheScythe.def().vars` sees 0.
Wanted: base `13` in `gen/cards.rs`.

## 8. Small query helpers (nice to have)

- `Creature.PetOwner?.Creature`: `g.pet_owner_creature(c) -> Option<CreatureId>` (used by `CalcifyPower`,
  `ReaperFormPower`, `SicEmPower`, `BoneFlute`; duplicated in two helpers).
- `Osty.CheckMissingWithAnim(owner)`: is `owner.IsOstyMissing`; the 14 Osty cards call `helpers_necrobinder::osty_check_missing`.
- `IEnumerable.TakeRandom(count, rng)` (`ToList().UnstableShuffle(rng).Take(count)`): `DrainPower` inlines it.
- `CardCmd.TransformTo<T>(card)`: `Seance` inlines `combat::create_card` + `CardCmd::transform`.
