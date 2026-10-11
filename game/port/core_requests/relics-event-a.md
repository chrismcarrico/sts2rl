# Core requests: relics-event-a

Four classes are blocked (1-4). Items 5-9 are places where `sts2-core` appears to disagree with the C# or where
the port had to pick a convention the engine could own; they do not block a class.

## 1. `potion-procure-at-slot` — `AlchemicalCoffer` (blocked)

C#: `AlchemicalCoffer.AfterObtained` calls `PotionCmd.TryToProcure(potions[i].ToMutable(), Owner, originalSlotCount + i)`;
`PotionCmd.TryToProcure(PotionModel potion, Player player, int slotIndex = -1)` forwards the index to
`Player.AddPotionInternal(potion, slotIndex)` (`-1` = first free slot).

`potion::try_to_procure(cx, id)` always uses the first free slot. The relic adds 4 slots and fills exactly the new
ones; with empty older slots the engine fills those instead, so the belt layout differs (the potions and the
`CombatPotionGeneration` draws are the same).

Wanted: `pub fn try_to_procure_at(cx: &mut Cx, id: PotionId, slot: Option<usize>) -> R<bool>` (same hooks; fails if
the given slot is occupied or out of range, as `AddPotionInternal` does).

## 2. `relic-setup-before-obtain` — `DustyTome` (blocked); also `ArchaicTooth`, `TouchOfOrobas`

C#: `Darv.GenerateInitialOptions` creates the relic instance and calls `dustyTome.SetupForPlayer(Owner)` *before*
offering it: `AncientCard = player.PlayerRng.Rewards.NextItem(ancient cards of the character's pool except
ArchaicTooth.TranscendenceCards).Id`. The draw happens when the options are generated, whether or not the tome is
picked. `DustyTome.AfterObtained` then adds that card (upgraded). `Orobas` does the same with
`ArchaicTooth.SetupForPlayer` / `TouchOfOrobas.SetupForPlayer` (their bool result decides whether the option exists).

In the engine a relic instance only exists inside `RelicCmd::obtain`, which calls `after_obtained` immediately, so an
event cannot hand a configured instance over. `DustyTome` keeps `AncientCard` in `state[ANCIENT_CARD]`
(`CardId as i32 + 1`) and, while that slot is 0, runs `SetupForPlayer` itself at pickup (one `Rewards` draw at the
wrong time: at pickup instead of at option generation, and not at all when the tome is offered but not picked).

Wanted: a way to obtain a relic with preset state, e.g.
`RelicCmd::obtain_with_state(cx, id, state: [i32; 6]) -> R<RelicRef>` and `EventOption::with_relic_state([i32; 6])`
honoured by `event::choose_ancient_relic`. The event then writes `DustyTome`'s `ANCIENT_CARD` slot.
`ArchaicTooth.TranscendenceUpgrades` / `TranscendenceCards` (needed by `Orobas`, `Darv`-side `DustyTome` setup and
`TouchOfOrobas`) currently live in `sts2-content-relics/src/helpers_relics_event_a.rs` (`TRANSCENDENCE_UPGRADES`); the
events crate cannot reach it, so it probably belongs in `sts2_core::shared`.

## 3. `golden-path-map` — `GoldenCompass` (blocked)

C#: `GoldenCompass.AfterObtained` sets `GoldenPathAct` and calls `await RunManager.Instance.GenerateMap()`;
`ModifyGeneratedMap(runState, map, actIndex)` returns `new GoldenPathActMap(runState)` when `GoldenPathAct == actIndex`.

Missing: (a) `run::generate_map(cx)` is private; (b) there is no constructor for `GoldenPathActMap`
(`MegaCrit.Sts2.Core.Map/GoldenPathActMap.cs`: 7 columns, one point per row in column 3 with the fixed type list
Monster, Unknown, Monster, RestSite, Monster, RestSite, Unknown, Treasure, Unknown, Treasure, Unknown, Shop, Elite,
RestSite, Elite, RestSite; boss at `(3, rows)`, start (Ancient) at `(3, 0)`), and `ActMap`'s point builders are private.

Wanted: `pub fn run::generate_map(cx: &mut Cx) -> R` and `pub fn map::golden_path() -> ActMap`; the relic's
`modify_generated_map` hook then replaces `cx.run_mut().map`. The ported parts (the saved act index and
`ModifyUnknownMapPointRoomTypes` -> `{Event}`) are live.

## 4. `merchant-purchase-ignore-cost` — `LordsParasol` (blocked)

C#: `LordsParasol.AfterRoomEntered` (for a `MerchantRoom`) runs `PurchaseEverything(inventory)`: for every stocked
`CharacterCardEntries`, then `ColorlessCardEntries`, then `RelicEntries`, then `PotionEntries` entry it calls
`entry.OnTryPurchaseWrapper(inventory, ignoreCost: true)`, and finally
`inventory.CardRemovalEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true, cancelable: false)`.
With `ignoreCost` no gold is lost and `Hook.AfterItemPurchased` gets `goldSpent = 0`; refills
(`ShouldRefillMerchantEntry`) still apply.

`shop::try_purchase` is private and always charges. Wanted:
`pub fn shop::purchase(cx: &mut Cx, info: ShopEntryInfo, ignore_cost: bool, cancelable: bool) -> R<bool>`
(the relic can enumerate the entries with `shop::entries` / `cx.run().shop`).

## 5. Card reward: REROLL stays available after rerolling (`Driftwood`)

C#: `CardReward.Reroll()` sets `CanReroll = false` and `Populate()` calls `CardRewardAlternative.Generate(this)`
again and refreshes the screen, so the REROLL alternative disappears after one use (and
`Hook.ModifyCardRewardAlternatives` runs again).
`rewards::select_card_reward` builds `alts` once before its loop, so REROLL can be chosen repeatedly.

## 6. Merchant `UpdateEntries` drops the hook's replacement (`FresnelLens`)

C#: `MerchantCardEntry.UpdateEntry()` passes the entry's own `CreationResult` to
`Hook.ModifyMerchantCardCreationResults`, and `CardCreationResult.ModifyCard` changes the entry's card.
`shop::try_purchase` (tail, "UpdateEntries") calls the hook on a temporary `vec![c]` and discards it, so a
`FresnelLens` bought in the shop does not enchant the remaining cards (and, if `Nimble` is stackable, the C#
re-enchant on every purchase is not reproduced).

## 7. `RelicBehavior::is_allowed_at_neow` default

C#: `RelicModel.IsAllowedAtNeow(player) => IsAllowed(player.RunState)`. The trait default returns `true` without
consulting `is_allowed`. `MassiveScroll` (`IsAllowed => Players.Count > 1`) therefore overrides both; any other
Neow relic that only overrides `is_allowed` would still be offered.

## 8. Card rewards do not react to relics obtained while they are on offer (`Glitter`, `FresnelLens`)

C#: `CardReward` subscribes to `Player.RelicObtained`; `OnRelicObtained(relic)` calls
`relic.TryModifyCardRewardOptions(Player, _cards, Options)` and `...Late(...)` on the cards already generated
(e.g. taking Glitter from a rewards screen enchants the card reward of the same screen). I found no equivalent in
`rewards.rs` / `cmd/relic.rs`.

## 9. Conventions the engine could own

- `MapPoint.quests` is `Vec<CardId>`; `FurCoat` marks points with itself (`point.AddQuest(this)`). The marker is
  only UI, so the port does not store it.
- `FurCoat` needs `int[] FurCoatCoordCols/Rows` (7 coordinates) plus two scalars: more than `[i32; 6]`. The port
  packs two coordinates per slot (`col << 8 | row`, 16 bits each). A `Vec<i32>` slot on `RelicInst` would be cleaner.
