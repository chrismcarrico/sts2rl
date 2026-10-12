# Notes: regent

All 123 classes are ported. Tests: `crates/sts2/tests/pkg_regent.rs`. Review: `port/review/content-regent.md`
(one finding, `RoyaltiesPower` and event combats, fixed; its "Verdicts" table confirms every item the porter had
marked as unsure and the oddity list below).

## Dropped (presentation)

- `PaleBlueDotPower.AfterModifyingHandDraw`: only `Flash()`.
- `MonologuePower.StackType` (computed from `StrengthApplied`): only decides whether the icon shows a number.
- `GalacticDust`: `_isActivating`, `DoActivateVisuals`, `UpdateDisplay`.
- `DecisionsDecisions`: `CardSelectorPrefs.PretendCardsCanBePlayed`.

## Kept although it looks like presentation

- `VoidFormPower.HideTemporaryZeroCostVisual()`: it sets `cardsPlayedThisTurn = 999999999`, which is what makes
  nothing free during the turn the power is applied or stacked. Ported as gameplay state (`data[0]`).

## Deliberate deviations and decisions

- **`MonologuePower` instance vars**: `DynamicVars.Strength` is kept as a delta over the canonical value in
  `data[STRENGTH_DELTA]`, `StrengthApplied` in `data[STRENGTH_APPLIED]`, `amountsForPlayedCards` in `cards`.
  `Dictionary.Add` throwing on a duplicate key is an `assert!`.
- **Lazy `CardFactory.GetDistinctForCombat`** (`BundleOfJoy`, `CosmicConcoction`): in C# each card is created just
  before it is added; here all are created first (`// LAZY:` comments). The shuffle happens before the first card
  either way; the review could not construct a differing game.
- **`RoyaltiesPower`**: `room.AddExtraReward` is `run::add_extra_reward`; skipped when there is no run (a sandbox
  combat has no room).
- **`GalacticDust`** uses `Mathf.FloorToInt((float)a / (float)b)`; ported with `f32` division and `floor`.
- **`HammerTimePower` / `HammerTime` / `Largesse`** are multiplayer only and ported literally.
- **`KinglyPunch` / `KinglyKick`**: `AfterCardDrawn` also fires for the opening hand, so a copy drawn on turn 1
  already has its bonus.
- **`ShiningStrike`**: `ExhaustOnNextPlay` has already been cleared by the engine's result-pile computation when
  `OnPlay` reads it (as in C#), so the check can only see the Exhaust keyword.

## C# oddities kept as they are

- `MeteorShower` reads `HittableEnemies` again for each of the two power applications.
- `Radiate` passes `cardPlay.Target` (always null for an all-enemies card) to `Calculate`.
- `Resonance` applies `-1` Strength to enemies regardless of the upgrade.
- `VoidForm+` only loses Ethereal; the power amount stays 2.
