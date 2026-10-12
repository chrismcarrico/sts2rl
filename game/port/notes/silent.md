# Notes: silent

All 128 classes are ported. Tests: `crates/sts2/tests/pkg_silent.rs`. Review: `port/review/content-silent.md`
(2 LOW, unreachable; its "Verdicts" table confirms every item the porter had marked as unsure and the oddity list below).

## Dropped (presentation)

- `BlurPower.AfterPreventingBlockClear`, `SneckoSkull.AfterModifyingPowerAmountGiven`: only `Flash()`.
- `FlankingPower.AfterApplied`: fills the `Applier` StringVar (player name). `NightmarePower`'s `Card` StringVar.
- `PoisonPower.CalculateTotalDamageNextTurn`: read only by `NHealthBar`.

## Deliberate deviations and decisions

- **`Nightmare`**: the C# calls `.SetSelectedCard` on the result of `PowerCmd.Apply` without a null check. The port
  skips it when `apply` returns `None` (review LOW-2: the original would crash there). `SetSelectedCard` itself (clone
  the card, clear its affliction, store it) is done by the card, writing `NightmarePower`'s `PowerInst::card` slot.
- **`TheHunt`** writes `CombatRoom.AddExtraReward` out itself (pending `AfterCombat::Event` list for an event-started
  combat, `Run::extra_rewards` otherwise; the review found this identical to `run::add_extra_reward`). In a sandbox
  combat (`!cx.in_run()`) there is no room and the reward is skipped; `TheHuntPower` is still applied.
- **`AfterimagePower` / `SerpentFormPower`**: `Dictionary.Add` on a duplicate key throws in C#; here an `assert!`.
- **`ShadowmeldPower`**: `(decimal)Math.Pow(2.0, Amount)` is `Dec::from_f64(2f64.powi(amount))`.
- **`DoubleDamagePower` / `TrackingPower`**: `dealer == Owner || Owner.Pets.Contains(dealer)` is `g.is_owner_or_pet`.
- **`OutbreakPower`**: the threshold is the literal 3 (`poisonThreshold`) as in C#, not the `Repeat` var.
- **`UpMySleeve._timesPlayedThisCombat`**: written, never read; kept in `state[0]` (cloned with the card).
- **`Flanking`, `Sneaky`, `FlankingPower`, `SneakyPower`** are multiplayer-only but ported literally.
- **`PaperKrane`** has no hooks; `ModifyWeakMultiplier` lives in `shared::multipliers`.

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
- `EchoingSlash` re-reads `hittable_enemies` on each pass and adds one pass per kill.
