# Notes: silent

128 files (126 ported in this pass; `AnticipatePower` and `HelicalDartPower` were already done):
**128 done, 0 blocked.** 136 tests in `crates/sts2/tests/pkg_silent.rs`. No blocking core request;
`port/core_requests/silent.md` lists five helpers that were composed inside the package.

## Deviation from the brief to review first

- **`Shiv.CreateInHand`** is a method of another content class and, per the brief, should live in
  `sts2_core::shared`. It is not there. Rather than block 11 classes on a six-line factory made only of
  engine commands, it is ported literally in each crate's `helpers_silent.rs` (four identical copies) and
  requested as `shiv-create-in-hand`. If the lead prefers the strict reading, those 11 classes
  (listed in the request) are the ones to flip to `blocked`.

## Dependencies on classes that are still stubs elsewhere

Tests only assert what this package controls.

- `Shiv` (cards-shared) is a stub: playing one does nothing yet. Tests that involve Shivs check creation,
  upgrade, keywords, play history (`KnifeTrap`, `HelicalDart`, `PhantomBladesPower`) and `Hook.ModifyDamage`
  with a Shiv as card source (`AccuracyPower`, `PhantomBladesPower`), never Shiv damage.
- Powers applied here but owned by other packages and still stubs: `BlockNextTurnPower`, `StranglePower`,
  `DrawCardsNextTurnPower`, `IntangiblePower`, `ThornsPower`, `FanOfKnivesPower`, `ArtifactPower`.
  The tests assert the amount applied only (so e.g. `Expose` is not tested against a working Artifact).
- `Inky` (enchantment) is a stub: `BladeOfInk` is tested for the enchantment id/amount only.

## Dropped (presentation)

- `BlurPower.AfterPreventingBlockClear`, `SneckoSkull.AfterModifyingPowerAmountGiven`: only `Flash()`.
- `FlankingPower.AfterApplied`: fills the `Applier` StringVar (player name). `NightmarePower`'s `Card` StringVar.
- `PoisonPower.CalculateTotalDamageNextTurn`: read only by `NHealthBar`.
- `OutbreakPower.InvokeDisplayAmountChanged`; its `DisplayAmount` (`timesPoisoned`) *is* ported (`display_amount`).
- VFX-only code, including the `TestMode.IsOff` blocks of `BouncingFlask` and `Nightmare`, the
  `NCombatRoom` loops of `CorrosiveWavePower`, `NoxiousFumesPower`, `TwistedFunnel`, `Haze.SpawnVfx`,
  `DaggerSpray.BeforeDamage`, `Neutralize`/`Slice`/`Suppress` anim delays, `ShouldGlowGoldInternal`,
  `FanOfKnives.OnEnqueuePlayVfx`; `KnifeTrap`'s last `AutoPlay` argument (`skipCardPileVisuals`).

## Decisions and places I was unsure

- **Player identity in powers**: `card.Owner.Creature != Owner` -> `player_creature() != me.owner`;
  `player == Owner.Player` / `card.Owner == Owner.Player` -> `creature(me.owner).is_player` (as in ironclad).
- **`AfterimagePower` / `SerpentFormPower` `Dictionary.Add`**: a duplicate key throws in C#; ported as an
  `assert!` like `RupturePower`. Each play adds in `BeforeCardPlayed` and removes in `AfterCardPlayed`, so it
  cannot fire in a normal play loop; an entry can only be left behind when the combat ends mid-play.
- **`Nightmare`**: C# calls `.SetSelectedCard` on the result of `PowerCmd.Apply` without a null check. The port
  skips the call when `apply` returns `None` (combat ending / owner cannot receive powers) instead of failing.
  `SetSelectedCard` itself (clone the card, clear its affliction, store it) is done by the card, writing
  `NightmarePower`'s `PowerInst::card` slot; the power panics (`expect`) if it reaches `BeforeHandDraw`
  with no card, where C# would throw a null reference.
- **`TheHunt`**: `CurrentRoom is CombatRoom` is taken as always true. The extra reward is only queued when
  `g.in_run()`; for an event-started combat it goes to the pending `AfterCombat::Event` list. The run-layer
  branch is tested by starting a sandbox combat inside a `Sim::new_run` game (with `phase` forced to `Combat`),
  not through a real map combat; reward generation from the queued entry is not tested here.
- **`EchoingSlash`**: `AttackContext` composed by hand (core request 2). `BeforeAttack`/`AfterAttack`
  listeners see a multi-target attack with hit count 1 + number of `AddHit` calls, as in C#.
- **`ShadowmeldPower`**: `(decimal)Math.Pow(2.0, Amount)` as an integer shift (core request 4).
- **`DoubleDamagePower` / `TrackingPower`**: `Owner.Pets` taken as the player's pets when the owner is the
  player and empty otherwise.
- **`OutbreakPower`**: threshold is the literal 3 (`poisonThreshold`) as in C#, not the `Repeat` var;
  `Owner.CombatState.HittableEnemies` is the enemy side whoever owns the power.
- **`UpMySleeve._timesPlayedThisCombat`**: written, never read; kept in `state[0]` (cloned with the card).
- **`Pinpoint.AfterCardEnteredCombat`** relies on the engine dispatching the hook to the entering card
  (tested). A clone skips it but inherits the original's cost modifiers.
- **`Flanking`, `Sneaky`, `FlankingPower`, `SneakyPower`** are multiplayer-only but ported literally (cheap);
  tested for pool exclusion and for the literal hook behaviour.
- **`PaperKrane`** has no hooks; `ModifyWeakMultiplier` already lives in `shared::multipliers` (tested: 0.60).
- **Relic `DamageVar`/`BlockVar` props** (`Tingsha`, `ToughBandages`) are read from the relic's var table.
- **Potions**: `AssertValidForTargetedPotion(target)` -> `expect`.
- **Process**: the package was ported in one pass and committed with its tests, not in ~20-class batches.

## C# behaviour that looks odd and is preserved

- `Tracking` applies 2 the first time and 1 afterwards (so the multiplier grows 2, 3, 4...).
- `BubbleBubble` does nothing at all to an enemy without Poison.
- `SneakyPower` triggers when the card's owner is **not** the power's owner (other players' attacks).
- `FlankingPower` multiplies by `Amount` (2) for every dealer except its applier, including dealer `null`.
- `PhantomBladesPower`: the bonus applies until a Shiv play has *finished* this turn, so every hit/target of
  the first Shiv gets it; the history check runs on every damage calculation.
- `Murder` counts every card drawn this combat, hand draws included. `MementoMori` counts `CardCmd.Discard`
  entries only (the end-of-turn flush is not a discard).
- `Finisher` / `Flechettes` with a count of 0 still run `BeforeAttack`/`AfterAttack` with no hits.
- `PreciseCut` counts the hand while the card is in the play pile (so "other cards" = whole hand).
- `SerpentFormPower` / `AfterimagePower` capture `Amount` when the play starts: the card that applies the
  power does not trigger it, and stacks added mid-play count from the next card.
- `EnvenomPower` applies Poison per hit that dealt unblocked damage, to whatever was hit.
- `CorrosiveWavePower` fires for every draw (hand draws too) but is removed at its owner's turn end.
- `PoisonPower.TriggerCount` sums `AccelerantPower` over the *living opponents* of the poisoned creature
  and is capped by the Poison amount; a dead owner stops being decremented but the loop continues.
- `ToughBandages` / `Tingsha` only react while it is the player's side's turn.
- `KnifeTrap` auto-plays Shivs out of the exhaust pile; they exhaust again afterwards.
- `Expose` removes Artifact entirely (not one stack) before applying Vulnerable.
