# Core requests: monsters-overgrowth

Nothing in this package is blocked. The items below work today with public engine pieces, but each one is a
cross-crate contract held together by duplicated literals; a named helper in `sts2_core::shared` would be safer.

## 1. `ceremonial-beast-set-stunned` — `PlowPower` -> `CeremonialBeast`

C#: `await ceremonialBeast.SetStunned(); await CreatureCmd.Stun(Owner, ceremonialBeast.StunnedMove, ceremonialBeast.BeastCryState.StateId);`

A power (powers crate) calls members of a monster class (monsters crate). Ported as:
- `SetStunned()`: `PlowPower` writes `MonsterInst::state[0]` (`ceremonial_beast::IS_IN_SECOND_PHASE`); the other
  two fields it touches only feed the animator.
- `StunnedMove`: registered as the stun move `"CeremonialBeast.StunnedMove"` in `helpers_monsters_overgrowth::register`.
- `BeastCryState.StateId`: the literal `"BEAST_CRY_MOVE"`.

The slot index and both strings are repeated in `plow_power.rs`. Wanted:

```rust
// sts2_core::shared::ceremonial_beast
pub const IS_IN_SECOND_PHASE: usize = 0;
pub const STUNNED_MOVE: &str = "CeremonialBeast.StunnedMove";
pub const BEAST_CRY_STATE_ID: &str = "BEAST_CRY_MOVE";
/// `SetStunned()` + `CreatureCmd.Stun(owner, StunnedMove, BeastCryState.StateId)`
pub fn stun_by_plow_removal(g: &mut Game, beast: CreatureId);
```

## 2. `infested-spawn-wriggler` — `InfestedPower` -> `Wriggler`, `PhrogParasiteElite`

C#: `wriggler.StartStunned = true; await CreatureCmd.Add(wriggler, CombatState, Owner.Side, PhrogParasiteElite.GetWrigglerSlotName(i));`

- `CreatureCmd.Add(monster, combatState, side, slotName)` takes an already configured monster. The engine's
  `CreatureCmd::add_on_side` creates and adds in one step, so the power calls `combat::create_creature`, writes
  `state[0]` (`wriggler::START_STUNNED`) and then `CreatureCmd::add_created`. The field has to be set before the
  creature is added because `graph()` is consulted when the first move is rolled.
  Wanted: `CreatureCmd::add_with(cx, monster, side, slot, setup: [i32; 2]) -> R<CreatureId>` (the summon
  counterpart of `Spawn::with`).
- `PhrogParasiteElite.GetWrigglerSlotName(i)` (`"wriggler{i + 1}"`) is a static method of an encounter called by a
  power; it is inlined in `infested_power.rs` as a table of the four names.

## 3. `creature-slot-name` — `Wriggler`

C#: `Creature.SlotName == "wriggler1"` in a conditional branch. `Creature::slot` is an index into the current
encounter's slot list; `helpers_monsters_overgrowth::slot_name(g, c)` maps it back. Wanted: `Game::slot_name(c) ->
Option<&'static str>` in `query.rs` (other acts' monsters will need it too).

## 4. Intent details that have no engine counterpart

- `new DebuffIntent(strong: true)` (`ShrinkerBeetle.SHRINKER_MOVE`): ported as `Intent::Debuff`. If the "strong"
  flag should be visible to agents, `Intent::Debuff` needs a variant or a flag.
