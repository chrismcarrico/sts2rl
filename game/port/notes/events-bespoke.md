# Notes: events-bespoke

Six events of package `events-ancient`: `TheArchitect`, `TinkerTime`, `Trial`, `EndlessConveyor`, `CrystalSphere`,
`FakeMerchant`. All are ported. Tests: `crates/sts2/tests/pkg_events_bespoke.rs`. Helpers live inside the event files
(`crystal_sphere::minigame` is a `pub mod`); there is no `helpers_events_bespoke.rs`. Review:
`port/review/content-events.md` (its "Verdicts" section confirms every item the porter had marked as unsure).

## TheArchitect

- Only the click sequence has gameplay meaning: one dialogue option per line but the last, then `PROCEED` (`WinRun`),
  then the event finishes and the run ends as a victory.
- `LoadDialogue` reads `SaveManager.Instance.Progress` (wins with this character / total wins). There is no profile,
  so `CHAR_VISITS = 0`: the character's first dialogue. `Rng.NextItem` over the single valid dialogue is still drawn.
- Dropped: the attack animations including `DivideWildly` and `Rng.Shuffle(shuffledVfx)` (on the event's own Rng,
  which nothing reads afterwards).
- `WinRun` never calls `SetEventFinished` in the C# (the act change takes over); the port calls `event::finish`.
- Its combat layout is declared through `EventBehavior::combat_layout_encounter` (review finding 1, fixed).

## TinkerTime

- `TakeRandom(2, Rng)` is one shuffle of all three, offer two: for the card types and again for the chosen type's riders.
- The preview cards built for hover tips are not created (no RNG).
- `MadScience` slots and the `RiderEffect` discriminants come from `sts2_core::shared::mad_science`.

## Trial

- `DoubleDown` (abandon-run popup): choosing the option stands for confirming the popup (`run::abandon`); cancelling
  it returns to the same page, which is the same as not choosing.
- `EntrantNumber` is rolled with `Rng.Chaotic` (display only): left at its canonical -1.

## EndlessConveyor

- State slots: `NUM_OF_GRABS`, `CURRENT_DISH`, `LAST_DISH_ID` (dish discriminants).
- Kept literally: the grab option is locked below 40 gold even when the dish on offer is the free Golden Fysh.
- `SuspiciousCondiment` uses `relic_bag::potion_options(g, &[])` for the character pool followed by the shared pool.

## FakeMerchant

- The six stocked entries live in event state slots 0-5, packed `(relic index + 1) | cost << 16`, 0 when sold; slot 6
  (`STARTED_FIGHT`) is `_startedFight`. `RELIC_COST = 50` is kept as a constant; the C# never reads it.
- Screen: `cx.choose` with `SelectKind::Shop`, one `ChoiceItem::ShopEntry` per stocked entry, skip = the proceed
  button. `shop::purchase` / `shop::entries` are not used: they work on `run.shop` and apply `ModifyMerchantPrice` and
  `ShouldRefillMerchantEntry`, which the C# only does when `CurrentRoom is MerchantRoom` (this is an `EventRoom`). The
  local `try_purchase` is `OnTryPurchaseWrapper` for a relic entry.
- The Foul Potion throw arrives through `EventBehavior::foul_potion_thrown` (called by `FoulPotion.on_use` via
  `event::foul_potion_thrown`).
- The event never calls `SetEventFinished` in the C# (the proceed button just opens the map); the port calls
  `event::finish` on leaving.
- Not modelled: `MapPointHistoryEntry.BoughtRelics` (run history).

## CrystalSphere

- `CrystalSphereMinigame` is a local value inside `run` (rebuilt identically on every replay). One decision = switch
  tool (`ChoiceItem::Text`), or click one fogged cell (`ChoiceItem::Cell`). Only fogged cells are clickable.
- There is no separate "proceed" decision: the C# proceed button only leaves the room, which is what finishing the
  event does here.
- Kept literally:
  - `PopulateItems` is retried while a placement failed; items of a failed attempt stay in `_items` and in the cells,
    and every attempt re-subscribes `OnItemRevealed` on all items, so an item from a failed attempt would be reported
    (and rewarded) once per attempt since its creation (`subscriptions` in the port). This looks like a C# bug;
  - the curse adds `Doubt` the moment it is uncovered and yields no reward.
- `rng.NextItem(items).ToMutable()` throws in the C# if the potion pools had no potion of the rarity; the port
  panics (`expect`).
