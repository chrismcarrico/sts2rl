# Review: run layer (everything outside combat)

Reviewer scope: `crates/sts2-core/src/run/*`, the run parts of `api.rs` / `exec.rs`, `combat.rs::dispose` / `room_info`,
against `RunManager`, `RunState`, `ActModel` + acts, `RoomSet`, the rooms, `Odds/*`, `Rewards/*`, `RewardsCmd`,
the factories, `RelicGrabBag`, `Entities.Merchant/*`, the rest-site options, the synchronizers, `EventModel` /
`AncientEventModel` / `EventOption`, `AscensionManager`, `MapTravel`.

Paths: Rust under `game/crates/sts2-core/src/`, C# under `.reference/src/`.

No HIGH finding: the paths every run goes through (run setup, act entry, room rolls, encounter/event pulls, normal
combat rewards, shop generation, rest site, treasure, act change) matched the C# in order, RNG stream and draw count
as far as I could read them. All findings below need specific content.

---

## MEDIUM

### M1. Reward hooks run after a combat whose encounter gives no rewards

- Rust: `run/rewards.rs:405-418` (`offer_for_combat_room_end`), called from `run/mod.rs:600-611`.
  With `gives_rewards == false` the reward list stays empty, but `generate(cx, rewards, Some(room))` (line 417) is
  still called, so `Hook.ModifyRewards` / `AfterModifyingRewards` run and whatever they add is populated and offered.
- C#: `MegaCrit.Sts2.Core.Nodes.Combat/NCombatUi.cs:364-379` (`OnCombatWon`): when `!room.Encounter.ShouldGiveRewards`
  it calls `ProceedWithoutRewards()` -> `RunManager.ProceedFromTerminalRewardsScreen()`. No `RewardsSet` is created,
  so `Hook.ModifyRewards` never runs. (`RewardsCmd.OfferForRoomEnd`'s `EmptyForRoom` branch is not on this path.)
- Situation: the Battleworn Dummy event (`BattlewornDummyEventEncounter`, `RoomType.Monster`,
  `ShouldGiveRewards => false`, the only such encounter) while owning Prayer Wheel, Amethyst Aubergine, or
  Wongo's Mystery Ticket with 5+ combats finished.
  - C#: no rewards screen; the event resumes straight away.
  - Rust: a rewards screen appears with an extra card reward (Prayer Wheel: 3 cards rolled on the `Rewards` rng and
    the rarity offset advanced), a gold reward (Amethyst Aubergine), or the ticket's relics (and the ticket is marked
    used). The Prayer Wheel case also shifts the `Rewards` stream before the event's own
    `Rewards.NextItem` potion / `PullNextRelicFromFront` in `resume`.
- Fix direction: skip `generate`/offer entirely when the encounter gives no rewards.

### M2. Extra combat rewards are offered after a last-act boss

- Rust: `run/rewards.rs:410-415`. For `Boss` in the last act the generated rewards are skipped, but
  `rewards.extend(extra)` is still executed.
- C#: `MegaCrit.Sts2.Core.Rewards/RewardsSet.cs:85-100` (`WithRewardsFromRoom`): the last-act-boss check returns at
  line 90, before both `GenerateRewardsFor` and the `combatRoom.ExtraRewards` append at line 96.
- Situation: a last-act boss fight in which something called `CombatRoom.AddExtraReward` (Royalties power -> gold,
  The Hunt -> card reward, Forbidden Grimoire power -> card removal).
  - C#: the rewards screen is empty (only hook-added rewards could appear).
  - Rust: the extra rewards are offered and can be taken.
  It changes outcomes at ascension 10 (`DoubleBoss`), where the first of the two final bosses is also
  "Boss in the last act": gold / a card / a card removal obtained there carries into the second boss fight. Without the
  second boss it only changes end-of-run state.

### M3. Merchant card restock does not exclude the card that was just bought (The Courier)

- Rust: `run/shop.rs:272-279`: on restock the entry's `card` is set to `None` *before* `populate_card_entry`
  (`shop.rs:128-135`) builds its exclusion list from `filter_map(|e| e.card)`, so the purchased card is not excluded.
- C#: `MegaCrit.Sts2.Core.Entities.Merchant/MerchantCardEntry.cs:156-160` (`RestockAfterPurchase`) calls `Populate()`
  while `CreationResult` still holds the purchased card; `Populate` (line 69-71) excludes every entry's
  `CreationResult.Card.CanonicalInstance`, the purchased one included.
- Situation: owning The Courier (`ShouldRefillMerchantEntry`), buy a card.
  - C#: the refilled slot can never show the card just bought, and the candidate list passed to
    `Shops.NextItem` is one shorter when that card matches the rolled rarity/type.
  - Rust: the same card can be rolled again, and because the candidate list differs the same rng value selects a
    different card whenever the bought card is in the rolled rarity/type bucket.

### M4. Merchant potion restock rolls the price twice (The Courier)

- Rust: `run/shop.rs:316-318`: `let _ = potion_cost(cx.g, np); let c = potion_cost(cx.g, np);` — two
  `Shops.NextFloat(0.95, 1.05)` draws, justified by a comment that `RestockAfterPurchase` calls `CalcCost` again.
- C#: `MegaCrit.Sts2.Core.Entities.Merchant/MerchantPotionEntry.cs:99-103` (`RestockAfterPurchase`) only calls
  `FillSlot(Array.Empty<PotionModel>())`; `FillSlot` (lines 43-48) calls `CalcCost()` once. One draw.
- Situation: owning The Courier, buy a potion. Rust consumes one extra `Shops` draw, so the new potion's price and
  every later `Shops` draw (later restocks in this shop, all later shops' sale slot, card picks, prices, potions)
  diverge from the C#.

### M5. A card reward that was opened and closed still reacts to relics obtained afterwards

- Rust: `run/rewards.rs:538-550`: after every selection, each newly obtained relic is run through
  `relic_modify_offered_card_reward` for every non-manual `Reward::Card` still in the list.
- C#: `MegaCrit.Sts2.Core.Rewards/CardReward.cs:117` subscribes `player.RelicObtained += OnRelicObtained` in the
  constructor and `CardReward.cs:293` unsubscribes at the end of `OnSelect()` regardless of whether the reward was
  completed (line 319 does the same in `OnSkipped`).
- Situation: elite rewards [gold, cards, relic]. The player opens the card reward and chooses Skip (the reward stays
  on the screen because `rewardComplete == false`), then takes the relic, which is Molten/Frozen/Toxic Egg, Silver
  Crucible, Glitter, Lava Lamp, Fresnel Lens, Lasting Candy, Silken Tress or Wing Charm, then reopens the card reward.
  - C#: the cards are unchanged (the reward unsubscribed when its screen closed).
  - Rust: the cards are modified by the new relic (e.g. upgraded).
  The same holds after picking one card with `ShouldAllowSelectingMoreCardRewards` and closing with cards left.
- Fix direction: a per-reward "has been opened" flag that stops the relic-obtained update.

---

## LOW

### L1. Treasure room: hook-added rewards are offered after the relic pick instead of before

- Rust: `run/treasure.rs:26-57`: gold, then the relic choice, then `rewards::generate(.., Some(&room))` / offer.
- C#: `MegaCrit.Sts2.Core.Nodes.Rooms/NTreasureRoom.cs:331-338` (`OpenChest`): `DoNormalRewards()` (gold), then
  `await _room.DoExtraRewardsIfNeeded()` (generate + offer), and only then `_relicCollection.InitializeRelics()`.
- Unreachable today: no relic/card adds rewards for a `TreasureRoom` (all `TryModifyRewards` implementers test for a
  combat room type; Driftwood only edits existing card rewards), so the generated set is always empty. It would matter
  (ordering of `Rewards` draws vs. the relic's pickup effects) as soon as some content adds a treasure reward.

### L2. `RelicGrabBag` refresh of a rarity that never had a deque

- Rust: `run/relic_bag.rs:106-112` re-reads the deque after `RefreshRarity`, so refreshed relics are found.
- C#: `MegaCrit.Sts2.Core.Runs/RelicGrabBag.cs:221-226`: `list = GetDeque(rarity)` returns a detached empty list when
  the dictionary has no entry; `RefreshRarity` then creates a new list in the dictionary, but the local `list` still
  points at the detached one, so the loop moves on to the next rarity.
- Only for a bag with `refreshAllowed` (the shared bag) asked for a rarity with no deque at all; the shared pool has
  relics of every rolled rarity, so this is not reachable in practice.

### L3. `AfterActEntered` for act 1 fires after Neow has been resolved

- Rust: `run/mod.rs:349-356` (`enter_act_start_room`): `enter_map_coord(start)` runs the whole Neow room (all its
  choices) and only then calls `hook::after_act_entered`.
- C#: `MegaCrit.Sts2.Core.Runs/RunManager.cs:1249-1258`: `EnterMapCoord` returns once the event room has been entered
  (first page shown), then `Hook.AfterActEntered` runs, before the player picks a Neow option.
- Only modifiers override `AfterActEntered` (out of scope), so nothing observable today. If a relic/card ever
  implements it, a relic obtained from Neow would wrongly receive the act-1 call in Rust.

### L4. `GetNextAllowedRarity` cycle detection

- Rust: `factory.rs:119-129` records every visited rarity and returns `None` on the first repeat.
- C#: `MegaCrit.Sts2.Core.Factories/CardFactory.cs` (`GetNextAllowedRarity`): the list only ever contains the initial
  rarity. Starting from a rarity outside the Common/Uncommon/Rare cycle (Basic) with nothing allowed, the C# loops
  forever while Rust returns `None`. Both are error states (`RollForRarity` never produces Basic); no gameplay effect.

### L5. Potion belt during nested card-selection screens

- Rust: `exec.rs:142-144` / `api.rs:411-414`: belt actions are offered only on `Rewards`, `CardReward`, `Shop`,
  `RestSite`, `Treasure`, `Event` requests (and on the map / in combat play).
- C#: `MegaCrit.Sts2.Core.Nodes.Potions/NPotionPopup.cs:433-456`: an `AnyTime` potion is usable (and any potion
  discardable) whenever `CanRemovePotions` is true and the owner is alive, including while a deck card-selection
  overlay (smith, shop removal, event card picks) is open.
- Effect is limited to potions used *during* such a selection instead of just before or after it.

---

## Checked and found equivalent

- Act selection (`act_selection` rng, one `NextItem` per act index, `ModelDb.Acts` order), `RunRngSet` / `PlayerRngSet`
  names and seeds (slot 0), event rng seed.
- `InitializeNewRun` order: shared bag populate, player bag populate (deque order = first appearance, one shuffle per
  deque, `UpFront`), ascension effects (Tight Belt, Ascender's Bane with `FloorAddedToDeck = 1`), then
  `GenerateRooms`: shared-ancient shuffle + one `NextInt` per later act, per act: event shuffle, weak / regular /
  elite grab bags with `AddWithoutRepeatingTags`, boss `NextItem`, ancient `NextItem`, second boss on the last act at
  A10; then `FinalizeStartingRelics`, then `EnterAct(0)`.
- `SetActInternal` (visited coords cleared, unknown odds reset), map rng name `act_{n}_map`, hook order
  `ModifyGeneratedMap` -> `ModifyGeneratedMapLate` -> `AfterMapGenerated`.
- `EnterMapPointInternal`: blacklist from the previous history entry and the new point's children, unknown-room roll
  (stream, iteration order, reset/increase rules, negative elite odds), encounter pull (wrap-around, second boss after
  the first), event pull (`IsAllowed`, visited ids, wrap-around, `ModifyNextEvent`, ancient also advances
  `eventsVisited`), history append before entering, `MarkRoomVisited` only for the base room.
- Combat rewards: gold ranges, Poverty truncation, `Math.Round` of the gold proportion, potion odds (elite bonus,
  forced, +-0.1), card rarity odds incl. Scarcity values and the boss offset, upgrade roll and act scaling, elite
  relic rarity roll + front pull + shared-bag removal, generation order (potion roll at construction, populate in
  list order, fixed-amount gold still draws once), hook-added rewards populated afterwards, unstable sort by
  `RewardsSetIndex`, reroll, alternatives, `AfterRewardTaken`.
- Treasure: rarity from `TreasureRoomRelics`, shared-bag front pull (player bag untouched until obtained), gold
  `Rewards.NextInt(42, 53)` with Poverty, Spoils Map.
- Merchant initial inventory: sale index, per-slot order (rarity on `Rewards`, card on `Shops`, upgrade roll on
  `Rewards`, price on `Shops`, second price roll for the sale slot), colorless slots, two relic rarity rolls before
  the back pulls, relic prices, three potions rolled before their prices, removal cost and Inflation, purchase flow
  and hook order, relic restock (blacklist includes the bought relic, one price roll).
- Rest site: generation before `AfterRoomEntered`, enablement, heal amount, smith, dig, cook, clone, hatch, option
  removal / `ShouldDisableRemainingRestSiteOptions`, leaving only after a choice.
- Events: `BeforeEventStarted` (ancient heal, Neow sets HP to 0 first, Weary Traveler), `CalculateVars`, dead-player
  check, enter hooks after the first page exists, event combats (history room entry, extra rewards, resume or map),
  The Architect after the last boss and victory.
- Boss -> next act vs. second boss via the map; free travel fallback on the last row.

## Not covered

- The individual events' content (`sts2-content-events`), individual relic/card hook bodies.
- Map generation internals (`map.rs`), `dotnet/*` primitives (`Rng`, `Dec`, rounding, grab bag, introsort), and
  `cmd/*` (relic obtain, card-pile add, heal, card selection) were taken as correct.
- Combat-side end-of-combat hooks (`AfterCombatEnd`, gold proportion calculation) beyond what `pump` consumes.
- Save/load (`SAVE_VERSION`, pre-finished rooms) and the tutorial / first-run branches (`NumberOfRuns == 0`).
- No tests were run; every finding is from reading both sides.
