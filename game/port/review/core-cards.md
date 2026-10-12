# Review: core cards (Rust port vs decompiled C#)

Scope: `crates/sts2-core/src/{card.rs, vars.rs, factory.rs, cmd/card.rs, cmd/card_pile.rs,
cmd/card_select.rs, cmd/forge.rs}` and the card parts of `state.rs`, against `CardModel.cs`,
`MegaCrit.Sts2.Core.Entities.Cards/*`, `CardCmd.cs`, `CardPileCmd.cs`, `CardSelectCmd.cs`,
`ForgeCmd.cs`, `CardFactory.cs`, the `DynamicVar` classes and `ListExtensions.cs`.

Method: read-only, line-by-line comparison. No tests were run; nothing was confirmed by execution.
Paths below are relative to `game/crates/sts2-core/src/` (Rust) and `.reference/src/` (C#).
Note: `cmd/card.rs` was being edited by someone else during the review (it grew from 330 to 344
lines); line numbers are as of the end of the review.

Result: one real behavioural difference (MEDIUM). Everything else compared equal, apart from
three LOW items that cannot be reached with today's content.

---

## MEDIUM

### M1. `PerfectFit` is ignored for cards that are in the draw pile when a shuffle runs on a non-empty draw pile (Reboot, Bottled Potential)

- Rust: `cmd/card_pile.rs:308-339` (`shuffle`), specifically lines 317-322; listener walk in
  `hooks.rs:358-364` (`combat_listeners` -> `push_card`, piles only).
- C#: `MegaCrit.Sts2.Core.Commands/CardPileCmd.cs:863-880` (hook at 876, draw-pile removal at
  877-880); `MegaCrit.Sts2.Core.Models.Enchantments/PerfectFit.cs:10-17`;
  `MegaCrit.Sts2.Core.Combat/CombatState.cs:449-467` (listeners come from the piles).

What C# does: builds `list = discard + draw`, `StableShuffle`s it, calls
`Hook.ModifyShuffleOrder(list)` **while the draw-pile cards are still in the draw pile**, and only
then removes them from the draw pile. A `PerfectFit` enchantment on a card in the draw pile is a
hook listener (its card is in a combat pile), so it moves its card to index 0 of the list.

What Rust does: removes every draw-pile card from `combat.draw` and sets `card.pile = None`
(lines 317-320) **before** calling `hook::modify_shuffle_order` (line 322). The listener snapshot
walks `ALL_PILES` only, so enchantments on those cards are not listeners and the hook never fires
for them. Their position stays wherever the Fisher-Yates shuffle put them. Cards that were in the
discard pile are unaffected (they are still in a pile during the hook), so the ordinary
"draw pile empty -> reshuffle discard" path is correct.

Situation: the player plays `Reboot` (`Models.Cards/Reboot.cs:25-29`: hand -> draw pile, then
`CardPileCmd.Shuffle`) or drinks `BottledPotential` (`Models.Potions/BottledPotential.cs:27-28`)
while a `PerfectFit`-enchanted card is in hand or already in the draw pile. C#: that card ends on
top of the draw pile and is drawn first by the draw that follows. Rust: it lands at a random
position. The Rust callers are `sts2-content-cards-defect/src/reboot.rs:43` and
`sts2-content-misc/src/potions/bottled_potential.rs:36`.

Not executed. To confirm: a combat test with a `PerfectFit` card in hand plus enough other cards
that it is unlikely to be on top by chance, play Reboot, and assert it is among the drawn cards
(existing `PerfectFit` tests are in `crates/sts2/tests/pkg_misc.rs:272,288`). A fix that matches
C# is to run the hook before detaching the draw-pile cards.

---

## LOW (not reachable with current content)

### L1. `DynamicVar.BaseValue` cap of 999,999,999 is not applied

- Rust: `state.rs:264-271` (`set_var`, `add_var`).
- C#: `MegaCrit.Sts2.Core.Localization.DynamicVars/DynamicVar.cs:41` (`_baseValue = Math.Min(value, 999999999m)`).

C# clamps every write to a card var; Rust stores the raw value. This only differs if a var exceeds
999,999,999 (an unbounded scaling card played an absurd number of times).

### L2. Random-transform replacement scope for a non-combat card while a combat exists

- Rust: `factory.rs:85-91` (`create_in_scope_of`: combat card only if the original is in a combat pile).
- C#: `MegaCrit.Sts2.Core.Models/CardModel.cs:1037` (`CardScope => CombatState ?? Owner.Creature.CombatState ?? RunState`),
  used by `MegaCrit.Sts2.Core.Factories/CardFactory.cs:180,186`.

If a **deck** card were randomly transformed while the player is in combat, C# would create the
replacement through the combat state and Rust through the run state. In Rust the difference is
whether the card is registered in `combat.all_cards` and freed at combat end. I found no content
that transforms a deck card mid-combat (all deck transforms are relic pickups and events), so this
is unreachable today.

### L3. `ShouldAddToDeck` / `AfterAddToDeckPrevented` ordering when adding several cards to the deck

- Rust: `cmd/card_pile.rs:153-172` (evaluates `should_add_to_deck` for every card, then runs all
  `after_add_to_deck_prevented` callbacks; skips cards that already failed).
- C#: `MegaCrit.Sts2.Core.Commands/CardPileCmd.cs:379-397` (per card: check, then immediately
  `await preventer.AfterAddToDeckPrevented`; also evaluates cards that already failed).

A preventer with limited charges would see a different order. No model in the reference overrides
`ShouldAddToDeck` (only the `AbstractModel` default exists), so there is no observable difference today.

---

## Checked and found equal

- **CanPlay / unplayable reasons** (`card.rs:320-346` vs `CardModel.cs` `CanPlay`,
  `PlayerCombatState.cs:190-209`): unplayable keyword, energy/star shortfall including the
  pay-excess-energy-with-stars rule, `NoLivingAllies` (always set for `AnyAlly` in single player),
  hook block, `IsPlayable`. `IsValidTarget` and the `PlayCardAction` gate (`combat.rs:841-853`).
- **Costs**: `GetWithModifiers` (negative base and X short-circuits, local modifier order, global
  hook only in a combat pile, int truncation, clamp at 0), `GetAmountToSpend`, `GetResolved`, all
  eight `Set*/Add*` variants and their expirations, `UpgradeBy` (clamping absolute modifiers),
  `ResetForDowngrade`, end-of-turn and after-play cleanup; star costs (`CurrentStarCost` zero-vs-
  negative-base rule, `GetStarCostThisCombat`, `UpgradeStarCostBy`, X stars); `SpendResources`
  (X capture, hook calls even at 0 energy, stars hook only when > 0).
- **Play wrapper** (`card.rs:415-508`): manual vs auto pile move, early return when the card has no
  combat state, result pile (dupe/power -> removed, `ExhaustOnNextPlay` cleared as a side effect),
  result-pile and play-count hooks, owner-dead early returns that skip the pile move and cost
  cleanup, effect-depth begin/end, enchantment then affliction `OnPlay`, `AfterCardPlayed` only
  while in progress, `CheckForEmptyHand`, cleanup.
- **AutoPlay**, `MoveToResultPileWithoutPlaying`, `OnTurnEndInHandWrapper`, Discard/DiscardAndDraw
  (Sly cards auto-played after the draw), Exhaust.
- **Upgrade/Downgrade/Clone/Dupe**: `IsEnding` guard, upgradable check, downgrade resets (vars,
  base cost, base star cost, keywords; keeps local cost modifiers and replay count; re-runs
  `OnEnchant` + `RecalculateValues` and affliction `AfterApplied`), clone resets (target, play
  index, deck version, removed flag, `ExhaustOnNextPlay`), dupe-of-dupe redirect and Exhaust removal.
- **Enchant / Afflict**: `CanEnchant`, `CanAfflict`, stacking, `ClearEnchantment`,
  `ClearAffliction` (BeforeRemoved then recalculate), `PickRandomTargets` (CombatCardGeneration
  shuffle and the odd `RemoveRange`).
- **Transform**: index capture and removal order, `PileIndexSort`, deck vs combat insertion, hook
  order, `AfterCardGeneratedForCombat` then `RemoveFromState`. `AfterTransformedFrom` is omitted in
  Rust but its only override (`SovereignBlade`) is presentation.
- **Piles**: `Add` (failure conditions, full-hand redirect to discard, Top/Bottom/Random index with
  `Rng.Shuffle.NextInt(count + 1)` after removal from the old pile, `AfterCardEnteredCombat`,
  deferred `AfterCardChangedPiles`), `AddDuringManualCardPlay`, `AddGeneratedCardsToCombat`,
  `RemoveFromDeck`, `RemoveFromCombat`, `Draw` (ceil of the decimal count, hand limit, shuffle-if-
  necessary, loop exits), `Shuffle` apart from M1 (discard-then-draw list order, sort by id then
  upgrade, Fisher-Yates on `Rng.Shuffle`, per-card over/ending exit, `AfterShuffle`),
  `AutoPlayFromDrawPile` (`CombatCardSelection` for Random), `AddToCombatAndPreview`, curses.
- **CardSelectCmd**: every variant's option list, ordering, auto-resolution condition and
  empty/ending guards. `FromChooseABundleScreen` asks the player (the non-test branch), per
  `testmode_decisions.md`.
- **ForgeCmd**: blade lookup order and dupe/exhaust filters, creation into hand, damage increase
  on all blades including exhausted ones, `AfterForge`.
- **CardFactory**: `FilterForCombat`, `GetDistinctForCombat` (full shuffle then take),
  `GetForCombat` (one `NextItem` per card), transformation pool choice and filters, one `NextItem`
  per transformation.
- **Dynamic vars**: `CalculatedVar.Calculate` (multiplier 0 outside an in-progress combat,
  `ExtraDamage` vs `CalculationExtra`), damage/block previews (hooks only for Hand/Play, base value
  passed to the hook, Osty as dealer). Previews are display-only.

## Not covered

- Content call sites of these commands (individual cards, relics, events, powers), including
  whether each passes the right RNG stream and pool to the factory.
- The generated card tables (`up_vars`, `up_cost`, keywords, pools, `sort_rank`) and the
  `introsort` and `Rng` ports, which I took as correct.
- Hook dispatch internals in `dispatch.rs` beyond the card-related entry points.
- Reward and merchant card generation (`CreateForReward`, `CreateForMerchant`, upgrade rolls).
- Epoch/unlock filtering in `GetUnlockedCards` (Rust assumes everything is unlocked).
- UI-side selection rules in the `N*SelectScreen` nodes, beyond a skim of how min/max/cancel are used.
