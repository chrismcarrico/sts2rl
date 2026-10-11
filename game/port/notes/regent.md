# Notes: regent

123 files: 121 done, 2 blocked (see `port/core_requests/regent.md`). Tests: `crates/sts2/tests/pkg_regent.rs`.

## Blocked (partial behaviour is live; `ported()` still returns false)

| File | Missing | What it does meanwhile |
|---|---|---|
| `particle_wall.rs` | `GetResultPileTypeForCardPlay()` override | gains the block, is discarded instead of returning to the hand |
| `void_form.rs` | `PlayerCmd.EndTurn` from inside a card play | applies `VoidFormPower`; the turn does not end |

## Dropped (presentation)

- `PaleBlueDotPower.AfterModifyingHandDraw` (`// DROPPED(AfterModifyingHandDraw)`): only `Flash()`.
- `MonologuePower.StackType` (computed from `StrengthApplied`): only decides whether the icon shows a number.
  `DisplayAmount` is ported (`display_amount`), as is `OrbitPower.DisplayAmount`.
- `GalacticDust`: `_isActivating`, `DoActivateVisuals`, `UpdateDisplay` (counter/status display; `DisplayAmount`
  is ported for the non-activating case).
- `DecisionsDecisions`: `CardSelectorPrefs.PretendCardsCanBePlayed` (how the selectable cards are drawn).
- VFX/SFX blocks in `Bombardment`, `Comet`, `GuidingStar`, `CrushUnder` (the `HittableEnemies` loop before the
  attack only spawns VFX, but the list it reads is kept because the power is applied to it afterwards),
  `ShouldGlowGoldInternal` (`HeavenlyDrill`), `Cmd.Wait`.

## Kept although it looks like presentation

- `VoidFormPower.HideTemporaryZeroCostVisual()` (called from `BeforeApplied` and `BeforePowerAmountChanged`):
  it sets `cardsPlayedThisTurn = 999999999`, which is what makes nothing free during the turn the power is
  applied or stacked. Ported as gameplay state (`data[0]`), reset by `BeforeSideTurnStart`.

## Decisions and places I was unsure

- **`player == Owner.Player` / `spender == Owner.Player` / `gainer == Owner.Player` in powers**: ported as
  `creature(me.owner).is_player`; `card.Owner.Creature == Owner` as `player_creature() == me.owner`
  (same convention as the ironclad package).
- **`MonologuePower` instance vars**: `DynamicVars.Strength` is kept as a delta over the canonical 1 in
  `data[0]` (`STRENGTH_DELTA`), `StrengthApplied` in `data[1]`, `amountsForPlayedCards` in `cards`.
  The `Monologue` card writes `data[0]` directly after applying the power (the C# assigns the instance var);
  the card's `Power` var is never upgraded, so the delta is always 0 today. `Dictionary.Add` throwing on a
  duplicate key is an `assert!` (a card being played while its own earlier play is still unfinished).
- **`MonologuePower.AfterSideTurnEnd`** removes the power first and then applies `-StrengthApplied` even when
  that is 0 (`PowerCmd::apply` ignores a zero amount, as in C#).
- **Lazy `CardFactory.GetDistinctForCombat`** (`BundleOfJoy`, `CosmicConcoction`, `foreach` over the enumerable):
  in C# each card is created just before it is added; here all are created first (`// LAZY:` comments). The
  shuffle happens before the first card either way, so only the creation order relative to hooks fired by
  `AddGeneratedCardToCombat` differs (card uids, not RNG).
- **`SummonForth`**: the `Where` enumerable is evaluated inside `CardPileCmd.Add`; nothing mutates before it,
  so it is collected up front. Dupes of the blade are included, as in C# (`OfType<SovereignBlade>()` has no
  `IsDupe` filter).
- **`HeirloomHammer`** `c.VisualCardPool.IsColorless`: see the core-requests file; hard-coded override list.
- **`GalacticDust`** uses `Mathf.FloorToInt((float)a / (float)b)`; ported with `f32` division and `floor`.
- **`Regalite`** `CreatureCmd.GainBlock(creature, BlockVar, null, fast: true)`: ported as `gain_block` with the
  var's value and `ValueProp::UNPOWERED` (the relic var's props).
- **`RoyaltiesPower`**: `room.AddExtraReward` is `run.extra_rewards.push(Reward::gold(amount))`; skipped when
  there is no run (sandbox combats have no room). Covered by a test that plays a real run combat.
- **`HammerTimePower` / `HammerTime` / `Largesse`**: multiplayer only. The power's loop over the other players is
  empty in single player; the cards are ported literally but cannot be obtained (pool test).
- **`KinglyPunch` / `KinglyKick`**: `AfterCardDrawn` also fires for the opening hand, so a copy drawn on turn 1
  already has +4 damage / -1 cost (tests assert this).
- **`ShiningStrike`**: `ExhaustOnNextPlay` has already been cleared by the engine's result-pile computation when
  `OnPlay` reads it (as in C#), so the check can only see the Exhaust keyword. The card is put on top of the
  draw pile during `OnPlay`; the engine then leaves it there.
- **`FencingManual` / `OrangeDough`**: `PlayerCombatState.TurnNumber <= 1` is `combat().turn_number <= 1`.
- **Forge amounts**: `SovereignBlade` (another package) is a stub, so tests can only see that a blade was
  created. See the core-requests file.

## C# oddities kept as they are

- `MeteorShower` reads `HittableEnemies` again for each of the two power applications.
- `Radiate` passes `cardPlay.Target` (always null for an all-enemies card) to `Calculate`.
- `Resonance` applies `-1` Strength to enemies regardless of the upgrade.
- `VoidForm+` only loses Ethereal; the power amount stays 2.
