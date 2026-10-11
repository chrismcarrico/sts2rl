# Notes: relics-combat

67 files (66 ported in this pass; `GamblingChip` was already done): **67 done, 0 blocked.**
74 tests in `crates/sts2/tests/pkg_relics_combat.rs`. No blocking core request;
`port/core_requests/relics-combat.md` lists three helpers composed inside the package and one table value.

## To review first

- **`UnsettlingLamp`** works around two engine gaps (requests 1 and 2): the
  `modify_power_amount_given_multiplicative` hook passes a `PowerId`, so `GetTypeForAmount` is
  re-implemented in the relic and, for the `Temporary*Power` families only, `power_type` is called with a
  dummy `PowerRef` (their implementation ignores it). Results are exact for today's content; if the lead
  prefers the strict reading, flip this one class to `blocked`.
- **`UnsettlingLamp._doubledPowers`** (a `List<PowerModel>`) is stored as one slot. Only one power can
  ever be added per combat (adding sets `TriggeringCard`, and `BeforePowerAmountChanged` returns early
  once it is set), and the list is only read by `HasDoubledTemporaryPowerSource`, so the slot holds the
  `InternallyAppliedPower` id of that power (0 if it is not a temporary power).
- **`PenNib._attackToDouble`** is a card reference; the slot holds uid + 1. Because card uids are reused
  after a combat, an extra `after_combat_end` hook (not a C# override) turns a leftover reference into a
  `STALE` sentinel that matches no card, which is what the dangling C# reference does. In normal play the
  reference is always cleared by `AfterCardPlayed` (the win check runs after the play), so this only
  matters when a play is cut short (owner dies mid-play).
- `Vambrace._triggeringCard` / `UnsettlingLamp._triggeringCard` use the same uid + 1 encoding; both are
  reset in `BeforeCombatStart` and `AfterCombatEnd` as in C#, so no stale handling is needed.

## Dropped (presentation only)

- `Flash()`, `Status = ...`, `InvokeDisplayAmountChanged`, `FlashSfx`, hover tips, VFX everywhere.
- `_isActivating` + `DoActivateVisuals` + `UpdateDisplay` in `BookOfFiveRings`, `HappyFlower`,
  `JossPaper`, `Kunai`, `Kusarigama`, `LetterOpener`, `Nunchaku`, `OrnamentalFan`, `PenNib`, `Pendulum`,
  `Shuriken`, `TuningFork`. `display_amount` returns the non-activating branch.
- Hooks whose body is only Flash/Status: `ChemicalX.BeforeCardPlayed`,
  `BeatingRemnant.AfterModifyingHpLostAfterOsty`, `TungstenRod.AfterModifyingHpLostAfterOsty`,
  `Pocketwatch.AfterModifyingHandDraw` / `AfterSideTurnStart`, `HappyFlower.AfterCombatEnd`,
  `Pendulum.AfterCombatEnd`, `MeatOnTheBone.BeforeCombatStart` / `AfterCurrentHpChanged`,
  `RippleBasin.AfterCardPlayed` / `BeforeSideTurnStart` / `AfterCombatEnd`,
  `Kusarigama.AfterCombatEnd`, `LetterOpener.AfterCombatEnd`, `OrnamentalFan.AfterCombatEnd`
  (these three only clear `IsActivating`/status; note the C# does *not* reset the attack/skill counter there).
- `LetterOpener.GetSkillsPlayedForTest`, `PhylacteryUnbound.SpawnsPets`.

## Simplifications that rely on single player

- `player == Owner` / `card.Owner == Owner` checks dropped as the brief says.
- `MiniatureCannon` / `StrikeDummy`: `if (dealer != Owner.Creature && cardSource.Owner != Owner) return 0`
  can never be true (every card is the player's), so the check is dropped; `dealer` is unused.
- `SturdyClamp.AfterPreventingBlockClear`: `this != preventer` is handled by the engine (only the
  preventer is called).
- `UnsettlingLamp`: `power.IsVisible` is always true here (`IsVisibleInternal` is never overridden and the
  target is an enemy), so the check is dropped.

## Kept literally (look odd, are in the C#)

- `PenNib.ModifyDamageMultiplicative`: `dealer != Owner.Creature && dealer != Owner.Osty` lets a null
  dealer through when there is no Osty (`null != null` is false).
- `Orichalcum.BeforeSideTurnEnd` does not check `participants`.
- `Nunchaku` and `TuningFork` count plays even when combat is no longer in progress; `TuningFork` has no
  `IsInProgress` check at all.
- `OrnamentalFan` resets its counter only in `BeforeSideTurnStart`; `Kusarigama` in `BeforeCombatStart`
  and `AfterSideTurnEnd`; `LetterOpener` in `BeforeCombatStart` and `AfterSideTurnStart` (not turn 1).
- `Bread.ModifyMaxEnergy` adds its energy outside combat too (`PlayerCombatState == null`).
- `MummifiedHand` makes up to four `CombatCardSelection.NextItem` calls; an empty list draws nothing.
- `CloakClasp` truncates `cards * Block` to `int` before gaining block; `BloodVial`/`Akabeko`/
  `MysticLighter` use `IntValue`.

## State slots

`[SavedProperty]` fields (`BookOfFiveRings.CardsAdded`, `HappyFlower.TurnsSeen`, `JossPaper.CardsExhausted`,
`LizardTail.WasUsed`, `Nunchaku.AttacksPlayed`, `PenNib.AttacksPlayed`, `Pendulum.TurnsSeen`,
`TuningFork.SkillsPlayed`) and private per-combat fields share `state`; the per-combat ones are reset
exactly where the C# resets them. `BeatingRemnant._damageReceivedThisTurn` is a `decimal` in C# but only
ever sums integer `UnblockedDamage`, so it is an `i32` slot. `PenNib::ATTACKS_PLAYED` and
`TuningFork::SKILLS_PLAYED` are `pub` for callers of `NotifyAttackPlayed` / `NotifySkillPlayed`.

## Unsure

- `IsAllowed` for `BookOfFiveRings` / `LuckyFysh` reads `run::total_floor_of(g)` in a run; I did not
  verify at which moment the relic grab bag evaluates it relative to the map-point history push.
- `LuckyFysh.IsAllowedInShops => false` is table-driven (`RelicDef.allowed_in_shops`); not re-checked here
  beyond the generated value.
- `InfusedCore` uses `BlockingPlayerChoiceContext` for `OrbCmd.Channel`; dropped like any choice context.

## Tests

Sandbox fights against `BigDummy` / `TenHpMonster`; damage and block are read from `LogEvent`s. Tests use
ported cards of other packages only as vehicles (`StrikeIronclad`, `DefendIronclad`, `Bash`, `Inflame`,
`Whirlwind`, `Dazed`, `DarkShackles`, Lightning orbs, Osty). `MysticLighter` sets a `Nimble` enchantment
directly on a Strike (enchantments are still stubs; Nimble only touches block).
