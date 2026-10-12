# Notes: relics-combat

All 67 classes are ported. Tests: `crates/sts2/tests/pkg_relics_combat.rs`. Review: `port/review/content-relics-cr.md`
(no findings; its "Verdicts" table confirms every item the porter had marked as unsure and the "kept literally" list).

## Non-obvious state encodings

- **`UnsettlingLamp`**: `state[0]` = `_triggeringCard` (uid + 1), `state[1]` = `_doubledPowers`, `state[2]` =
  `_isFinishedTriggering`. `_doubledPowers` (a `List<PowerModel>`) is one slot: only one power can be added per combat
  (adding sets `TriggeringCard`, which blocks further adds) and the list is only read by
  `HasDoubledTemporaryPowerSource`, so the slot holds that power's `InternallyAppliedPower` id + 1 (0 if it is not a
  temporary power). See the open core requests for how it gets a power's type from a `PowerId`.
- **`PenNib._attackToDouble`** is a card reference; `state[1]` holds uid + 1. Because card uids are reused after a
  combat, an extra `after_combat_end` hook (not a C# override) turns a leftover reference into a `STALE` sentinel that
  matches no card, which is what the dangling C# reference does.
- `Vambrace._triggeringCard` / `UnsettlingLamp._triggeringCard` use the same uid + 1 encoding; both are reset at combat
  start and end as in C#, so they need no stale handling.
- `[SavedProperty]` fields and private per-combat fields share `state`; the per-combat ones are reset exactly where
  the C# resets them. `BeatingRemnant._damageReceivedThisTurn` is a `decimal` in C# but only sums integer
  `UnblockedDamage`, so it is an `i32` slot. `pen_nib::ATTACKS_PLAYED` and `tuning_fork::SKILLS_PLAYED` are `pub`.

## Dropped (presentation only)

- `_isActivating` + `DoActivateVisuals` + `UpdateDisplay` in the counter relics; `display_amount` returns the
  non-activating branch.
- Hooks whose body is only Flash/Status are marked `// DROPPED(Hook)` in the files.
- `UnsettlingLamp`: `power.IsVisible` is always true there (`IsVisibleInternal` is never overridden and the target is
  an enemy), so the check is dropped.

## Kept literally (look odd, are in the C#)

- `PenNib.ModifyDamageMultiplicative`: `dealer != Owner.Creature && dealer != Owner.Osty` lets a null
  dealer through when there is no Osty (`null != null` is false).
- `Orichalcum.BeforeSideTurnEnd` does not check `participants`.
- `Nunchaku` and `TuningFork` count plays even when combat is no longer in progress.
- `OrnamentalFan` resets its counter only in `BeforeSideTurnStart`; `Kusarigama` in `BeforeCombatStart`
  and `AfterSideTurnEnd`; `LetterOpener` in `BeforeCombatStart` and `AfterSideTurnStart` (not turn 1).
- `Bread.ModifyMaxEnergy` adds its energy outside combat too (`PlayerCombatState == null`).
- `MummifiedHand` makes up to four `CombatCardSelection.NextItem` calls; an empty list draws nothing.
