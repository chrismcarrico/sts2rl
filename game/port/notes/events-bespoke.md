# Notes: events-bespoke

Six events of package `events-ancient`: `TheArchitect`, `TinkerTime`, `Trial`, `EndlessConveyor`,
`CrystalSphere` (done) and `FakeMerchant` (blocked on a core decision, fully live). Tests:
`crates/sts2/tests/pkg_events_bespoke.rs`. Helpers live inside the event files (`crystal_sphere::minigame`
is a `pub mod`); there is no `helpers_events_bespoke.rs`.

## TheArchitect

- Only the click sequence has gameplay meaning: one dialogue option per line but the last
  (`THE_ARCHITECT.dialogue.<n>`), then `PROCEED` (`WinRun`), then the event finishes and
  `run::enter_next_act` ends the run as a victory.
- `LoadDialogue` reads `SaveManager.Instance.Progress` (wins with this character / total wins). The
  simulator has no profile, so `CHAR_VISITS = 0`: the character's `VisitIndex = 0` dialogue (Ironclad 2
  lines, Silent 1, Defect 3, Necrobinder 2, Regent 3). The line counts of the later dialogues are in the
  table for whoever adds progress. `Rng.NextItem` over the single valid dialogue is still drawn.
- Dropped: `OnRoomEnter` (score, animation), speech bubbles, the attack animations including
  `DivideWildly` and `Rng.Shuffle(shuffledVfx)` (damage-number VFX on the event's Rng; nothing reads that
  Rng afterwards - this is the gate's "Shuffle: 1 use in C#, 0 in Rust" note), `TriggerVictory`.
- `WinRun` never calls `SetEventFinished` in the C# (the act change takes over); the port calls
  `event::finish`.

## TinkerTime

- `TakeRandom(2, Rng)` is `ToList().UnstableShuffle(rng).Take(2)`: one shuffle of all three, offer two -
  for the card types and again for the chosen type's riders.
- The preview cards built for hover tips (`GetCardTypeHoverTip`, `GetRiderHoverTip`) are not created.
- `MadScience` slots (`TINKER_TIME_TYPE = 0`, `TINKER_TIME_RIDER = 1`) and discriminants are repeated from
  `sts2-content-cards-shared/src/mad_science.rs`; the test checks the card's `card_type` through the
  registry, so a drift would be caught.

## Trial

- `DoubleDown` (abandon-run popup): choosing the option stands for confirming the popup; cancelling it
  returns to the same page, which is the same as not choosing. Implemented as `cx.g.lost = true` (core
  request 3). Unsure whether abandoning should be told apart from dying.
- `EntrantNumber` is rolled with `Rng.Chaotic` (display only): left at its canonical -1.
- Page keys: the C# shows `TRIAL.trialFormat` / `TRIAL.trialResult` with the story/result inserted; the
  port passes the inserted page's own key (`TRIAL.pages.MERCHANT.description`, ...).

## EndlessConveyor

- State: `NUM_OF_GRABS`, `CURRENT_DISH`, `LAST_DISH_ID` (dish discriminants). `RollDish` runs in
  `calculate_vars` (as `CalculateVars`) and after every grab; every fifth roll is the Seapunk Salad and
  draws nothing; the others draw one `NextFloat()`.
- Kept literally: the grab option is locked below 40 gold even when the dish on offer is the free Golden
  Fysh; if float rounding ever made `num4 >= total`, the dish would stay unchanged (as in the C#).
- `SuspiciousCondiment` uses `relic_bag::potion_options(g, &[])` for
  `Character.PotionPool.GetUnlockedPotions().Concat(SharedPotionPool...)` (same expression as
  `PotionFactory.GetPotionOptions`).

## FakeMerchant (blocked: `fake-merchant-foul-potion-thrown`)

- Inventory: `BeforeEventStarted` shuffles the nine fakes with the event's Rng, takes six, and prices each
  through `MerchantRelicEntry.CalcCost` = `Round(50f * PlayerRng.Shops.NextFloat(0.85f, 1.15f))` (the gate's
  f32/f64/`Shops` notes: the float math and the stream are inside `MerchantRelicEntry`, not in
  `FakeMerchant.cs`). `relicCost = 50` is kept as a constant; the C# never reads it (each fake's
  `MerchantCost` is 50).
- The six entries live in event state slots 0-5, packed `(relic index + 1) | cost << 16`, 0 when sold;
  slot 6 is `_startedFight`.
- Screen: `cx.choose` with `SelectKind::Shop`, one `ChoiceItem::ShopEntry { Relic, cost, affordable }` per
  stocked entry, skip = the proceed button. `shop::purchase` / `shop::entries` are not used: they work on
  `run.shop` and apply `ModifyMerchantPrice` and `ShouldRefillMerchantEntry`, which the C# only does when
  `CurrentRoom is MerchantRoom` (this is an `EventRoom`). The local `try_purchase` is
  `OnTryPurchaseWrapper` for a relic entry: gold check, `LoseGold`, `RelicCmd.Obtain`, clear,
  `Hook.AfterItemPurchased`. An unaffordable entry can be picked and does nothing, like in `shop::browse`.
- The Foul Potion: see core request 1. `AfterPotionUsed` hooks fire before the combat is set up.
- The event never calls `SetEventFinished` in the C# (the proceed button just opens the map); the port
  calls `event::finish` on leaving. After the fight the room is left directly
  (`shouldResumeAfterCombat: false`).
- `IsAllowed`'s `Players.Count > 1` is multiplayer only.
- Not modelled: `MapPointHistoryEntry.BoughtRelics`.

## CrystalSphere

- `CrystalSphereMinigame` is a local value inside `run` (rebuilt identically on every replay). One
  decision = switch tool, or click one fogged cell. Only fogged cells are clickable (`NCrystalSphereCell`
  drops mouse and focus once uncovered). The minigame starts with the big tool.
- There is no separate "proceed" decision: the C# proceed button appears after the rewards and only leaves
  the room, which is what finishing the event does here.
- Kept literally:
  - the corner clearing (two rounds of orthogonal growth from each corner = 24 cells);
  - `PopulateItems` retried up to 10 times while a placement failed; items of a failed attempt stay in
    `_items` *and in the cells*, items after the first failure are created but not placed (no draw), and
    every attempt re-subscribes `OnItemRevealed` on all items - so an item from a failed attempt would be
    reported (and rewarded) once per attempt since its creation. This looks like a C# bug; it cannot
    happen on the real 11x11 board as far as I can tell (51 item cells in 97), and is covered by a direct
    test of `Minigame::populate_items` on a doctored board;
  - clearing order of the big tool (left, right, up, down, four diagonals, centre), which fixes the
    reveal order and therefore the reward order and RNG draws;
  - the curse adds `Doubt` the moment it is uncovered and yields no reward.
- Rewards (`OfferCrystalSphereRewards`): `ToReward` for each revealed item in reveal order (a potion draws
  `rng.NextItem` of its rarity there), then `RewardsCmd.OfferCustom`; every reward carries the event's Rng
  (`SetRng` / `WithRngOverride`). The card reward has no `NoUpgradeRoll` flag, so each card also rolls for
  an upgrade on the event's Rng.
- Unsure: `rng.NextItem(items).ToMutable()` throws in the C# if the potion pools had no potion of the
  rarity; the port panics (`expect`).

## Framework observations

- Potions cannot be used while a room choice is pending (core request 1a): in the C# the belt works in
  shops, events and rest sites.
- `EndlessConveyor.IsAllowed`, `CrystalSphere.IsAllowed`, `FakeMerchant.IsAllowed` use `g.player.gold` /
  `g.act_index` directly (single player).
