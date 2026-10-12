# Notes: monsters-overgrowth

All classes are ported (28 monsters, 20 encounters, 6 powers). Tests: `crates/sts2/tests/pkg_monsters_overgrowth.rs`.
Review: `port/review/content-powers-overgrowth.md` (no finding in this package; its "Verdicts" table confirms every
item the porter had marked as unsure and the oddity list below).

## Slots other classes use

| Class | Slot | Meaning | Written by |
|---|---|---|---|
| `Wriggler` | `state[START_STUNNED]` | `StartStunned` | `InfestedPower` |
| `Inklet` | `state[MIDDLE_INKLET]` | `MiddleInklet` | `InkletsNormal` |
| `KinFollower` | `state[STARTS_WITH_DANCE]` | `StartsWithDance` | `TheKinBoss` |
| `CeremonialBeast` | `state[IS_IN_SECOND_PHASE]` (`sts2_core::shared::monsters::ceremonial_beast`) | `IsInSecondPhase` | `PlowPower` (`SetStunned()`) |
| `SlowPower` | `data[0]` | `DynamicVars["SlowAmount"]` | itself |

`CeremonialBeast.StunnedMove` is registered as a stun move in `helpers_monsters_overgrowth::register`.

## Dropped (presentation)

- `SlowPower.AfterModifyingDamageAmount`: only `Flash()`.

## Decisions

- **Unreachable states.** `Inklet`'s `INIT_RAND` branch state (not in the C# state list) is left out of the graph.
  `PhrogParasite`'s `RAND` and `CeremonialBeast`'s `STUN_MOVE` are in the graph but nothing leads to them: `PlowPower`
  stuns through `monster::stun_internal_with` with the registered stun move instead.
- **`InfestedPower`** builds the Wrigglers with `combat::create_creature` + `CreatureCmd::add_created` so that
  `StartStunned` is set before the first move is rolled.
- **`PlowPower`**: `GetPowerInstances<TemporaryStrengthPower>()` is "powers whose table `base` is
  `PowerBase::TemporaryStrength`". For any owner other than a Ceremonial Beast it uses the plain stun.
- **`Wriggler`** needs an encounter with the four `wrigglerN` slots: with no matching slot the conditional state
  panics, as the C# throws.

## Unverified against the live game

- **`CubexConstruct` starts without its 13 block.** `AfterAddedToRoom` runs from `StartCombatInternal` before
  `IsInProgress` is set, and `CreatureCmd.GainBlock` returns early on `IsOverOrEnding`. The port matches the decompiled
  code (confirmed by the review); whether the shipped game shows 13 block on turn 1 cannot be settled from the source.
  If it does, the fix belongs in the engine's `gain_block` guard, not in `cubex_construct.rs`.

## C# behaviour that looks odd and is preserved

- **`Flyconid` can break its own cooldowns.** When all three branch weights are 0, `NextFloat(0)` returns 0 and the
  first branch (Vulnerable Spores) is returned; the engine does the same.
- `SlowPower` counts every finished card play of anyone (no owner check), and the multiplier only applies to powered
  attacks against its owner.
- `PhrogParasite`'s move order is fixed although the class builds a random branch state.
- `TrackerRubyRaider` applies Frail once and then only attacks; `KinFollower` at slot1 opens with Power Dance.
- `BygoneEffigy`'s `SLEEP_MOVE_2` is never reached.
- `SlimesWeak`: the second small slime is `NextItem` over the one remaining element, which still draws.
