# Run-layer oracle (branch `port/oracle`)

`game/oracle` now also runs the ORIGINAL run-layer code and writes two goldens next to the existing ones
(`crates/sts2-core/tests/golden/`):

* `run_setup.json` - 40 seeds x 5 characters x ascension {0, 3, 6, 10} = 800 fresh runs: acts chosen, per act the
  shared-ancient subset, shuffled events, normal / elite encounter lists, boss, second boss (A10), ancient; both relic
  grab bags right after `Populate` (deque order per rarity); max potion slots / Ascender's Bane; all 15 rng counters;
  plus the per-event Rng (`new Rng(player, eventId)`) for every event and seed. Equal sections are interned (`blobs`).
* `rolls.json` - 16 seeds x 5 x 4 = 320 cases, each script on its own fresh run, each ending with all 15 rng counters:
  `unknown*` (40 `UnknownMapPointOdds.Roll`, with / without / mixed Shop blacklist), `rooms` (end-of-combat rewards for
  20 monster / elite / boss rooms over 3 acts: potion odds roll, gold, potion, 3 cards with upgrade flags, elite relic,
  rarity offset and potion odds after every room), `card_factory` (`CreateForReward` with 7 non-room option sets x 3
  acts), `relics` / `relics_exhaust` / `relics_late` (`RelicFactory` pulls front / back, fixed / rolled rarity, merchant
  filter, draining to Circlet, floor 41+), `potions` (`PotionFactory`, 4 entry points), `shops` (3 complete
  `MerchantInventory.CreateForNormalMerchant` with every price + removal cost), `transforms`
  (`CreateRandomCardForTransform`, both overloads), `treasure` (shared grab bag with refresh), `combat_cards`
  (`GetDistinctForCombat` / `GetForCombat`), `shop_restock_cards` / `shop_restock_potions` (The Courier).
  Ascension-independent scripts only run for some ascension levels (file size); see `RunGolden.Rolls`.

Models are referenced by index into the entry tables at the top of each file.

## Regenerate

    python3 tools/gen_oracle_stubs.py            # oracle/ModelData.g.cs from .reference (checked in; --check to verify)
    cd oracle && dotnet run --project oracle.csproj -- ../crates/sts2-core/tests/golden             # everything (~75 s, maps dominate)
    cd oracle && dotnet run --project oracle.csproj -- ../crates/sts2-core/tests/golden --run-only  # run_setup.json + rolls.json (~5 s)
    cargo test -p sts2-core --test golden_run && cargo test -p sts2 --test golden_run

Output is deterministic (regenerating leaves the tree clean).

## What is original code

Compiled VERBATIM from `.reference/src` (see `oracle.csproj`): `Odds/*` (AbstractOdds, CardRarityOdds, PlayerOddsSet,
PotionRewardOdds, RunOddsSet, UnknownMapPointOdds), `RelicGrabBag`, `RelicFactory`, `PotionFactory`, `CardFactory`,
`CardCreationOptions` (+ Flags / Source / CardRarityOddsType / GameMode), `MerchantInventory`, `MerchantEntry`,
`MerchantCardEntry`, `MerchantRelicEntry`, `MerchantPotionEntry`, `MerchantCardRemovalEntry`, `PurchaseStatus`,
`RunRngSet`, `PlayerRngSet`, `RoomSet`, `AscensionManager`, `AscensionLevel`, `ModelId`, `IEnumerableExtensions`,
`CardRarityExtensions`, `CardCreationResult`, `RoomTypeExtensions`, the enums (`CardRarity`, `CardType`,
`CardMultiplayerConstraint`, `PileType`, `RelicRarity`, `PotionRarity`, `EncounterTag`, `RoomType`, `RunRngType`,
`PlayerRngType`, `GoldLossType`, `PotionProcure*`), next to what was already there (`MegaRandom`, `Rng`,
`ListExtensions`, `GrabBag`, the map classes).

Method bodies COPIED verbatim into `ModelStubs.cs` (each with a comment naming file and member), because the file
itself drags in Godot / UI / networking:

* `ActModel`: `GenerateRooms`, `AddWithoutRepeatingTags`, `GetRandomList`, `ApplyDiscoveryOrderModifications`,
  `SetSharedAncientSubset`, `SetSecondBossEncounter`, `GetNumberOfRooms`, the `All*Encounters` filters; per act
  (`Models.Acts/*.cs`): `GetUnlockedAncients`, `IsUnlocked`, `GetMapPointTypes`.
* `RunManager`: `GenerateRooms`, `InitializeNewRun`, `SetStartedWithNeowFlag`, `ShouldApplyTutorialModifications`,
  `HasAscension`.
* `RunState`: `CreateForNewRun` / constructor (reduced), `CreateCard`, `GetPlayerSlotIndex`, `TotalFloor`;
  `IRunState.CardMultiplayerConstraint`; `Player.InitializeSeed`, `PopulateRelicGrabBagIfNecessary`.
* `ModelDb.ActsByIndex`, `AllCardPools`; `UnlockState.SharedAncients`; `AscensionHelper.GetValueIfAscension` (x3),
  `HasAscension`, `PovertyAscensionGoldMultiplier`.
* `CardModel.IsUpgradable`, `Pool`; `CardPoolModel.GetUnlockedCards`, `AllCardIds`; `RelicModel.MerchantCost`,
  `IsBeforeAct3TreasureChest`, the 20 `IsAllowed` overrides (classified by the generator, which aborts on a body it does
  not recognise); `EncounterModel.SharesTagsWith`, `MinGoldReward`, `MaxGoldReward`.
* In `RunGolden.cs` (scripts): the statements of `StartRunLobby.BeginRunLocally` (act selection),
  `RewardsSet.GenerateRewardsFor` / `RollForPotionAndAddTo` / `GenerateWithoutOffering` and the four `Populate()`
  bodies (`rooms` script), `TreasureRoomRelicSynchronizer.BeginRelicPicking` (`treasure` script).

Stub data: `ModelData.g.cs` from `tools/gen_oracle_stubs.py` (defs.json for ids / rarity / type / constraint / upgrade
level; pool member order, act event / encounter / ancient lists, shared lists, act + character order, encounter tags /
room type / weak flag, relic shop flags and merchant cost scraped from the C# and cross-checked against defs.json:
0 mismatches). `Hook.*` = no listeners; `UnlockState.all`; `TestMode` off; every act discovered.
The one deliberate exception: `Hook.CourierOwned` makes `ModifyMerchantPrice` / `ShouldRefillMerchantEntry` behave like
`TheCourier.cs` for the two restock scripts.

## Divergences found (Rust left untouched; tests `#[ignore]`d in `crates/sts2/tests/golden_run.rs`)

1. **Merchant card restock does not exclude the bought card** - `merchant_card_restock_with_the_courier_matches_oracle`.
   C# `MerchantEntry.OnTryPurchaseWrapper` calls `RestockAfterPurchase` instead of `ClearAfterPurchase`, so
   `MerchantCardEntry.Populate()` still sees the bought card in `_inventory.CardEntries` and excludes it.
   `run::shop::purchase` clears `e.card` first. First diff: seed ABCDEFGHJK, Ironclad, A0, purchase #0: expected
   SETUP_STRIKE, got POMMEL_STRIKE (rng consumption equal).
2. **Merchant potion restock rolls the price twice** - `merchant_potion_restock_with_the_courier_matches_oracle`.
   C# `MerchantPotionEntry.RestockAfterPurchase` = `FillSlot(...)` = create + ONE `CalcCost()` (3 Shops draws);
   `run::shop::purchase` calls `potion_cost` twice (4 draws). Shops counter after one restock: Rust 28 -> 32, original
   3 per restock (28 -> 49 after 7). First visible diff: same case, purchase #1: expected COLORLESS_POTION cost=40, got
   LIQUID_BRONZE cost=57. Related, not yet observable: the original can restock a potion another slot already holds, and
   `ShopEntryInfo::Potion(id)` + `position(..)` would then restock the wrong slot.
3. **Last-act boss room still offers extra rewards** - `last_act_boss_room_offers_no_rewards_at_all` (found by reading,
   not golden-driven). `RewardsSet.WithRewardsFromRoom` returns before `combatRoom.ExtraRewards` are added;
   `run::rewards::offer_for_combat_room_end` does `rewards.extend(extra)` regardless.

Everything else listed above matches the original for every case, including all rng counters.

## Not covered

* `RewardsSet` / `Reward` classes, `CombatRoom`, `RunManager` room entry, `TreasureRoom`, rest site: UI / networking
  bound; only the statements listed above were copied.
* Event order consumption (`RoomSet.EnsureNextEventIsValid`, `ActModel.PullNextEvent`): needs every event's
  `IsAllowed`; encounter order consumption (`PullNextEncounter`) is private on the Rust side.
* Relic restock with The Courier (`MerchantRelicEntry.RestockAfterPurchase`): the Rust purchase really obtains the
  relic (pickup effects, price hooks), the oracle does not.
* Anything with real hook listeners (relics changing rewards, odds, prices), multiplayer, the first-run tutorial
  branches (`NumberOfRuns == 0`), locked epochs.
* Test-setup note: `Game::total_floor` is a cache of the history length that `run::enter_map_point` maintains;
  most `is_allowed` ports read the cache (`helpers::is_before_act3_treasure_chest`), LuckyFysh / BookOfFiveRings read
  the history. Equal in play, but a test that fakes floors has to set both.
