# Core requests: relics-run

Nothing is blocked: all 53 relics are ported and tested. The requests below are places where the run
layer in `sts2-core` disagrees with the C# in a way a relic of this package exposes. In each case the
relic is a literal port and the difference sits in the engine, so no workaround was added.

## 1. `merchant-update-entries` — egg bought in a shop does not upgrade the cards still on sale

C#: `MerchantInventory.UpdateEntries` (subscribed to every entry's `PurchaseCompleted`) calls
`MerchantCardEntry.UpdateEntry()`, which runs `Hook.ModifyMerchantCardCreationResults(runState, player, [CreationResult])`
on the entry's own `CardCreationResult`; `EggRelicHelper.UpgradeValidCards` then calls
`CreationResult.ModifyCard(upgradedClone)`, so the entry sells the upgraded clone from then on.

Engine: `run/shop.rs` `try_purchase`, the `// UpdateEntries` tail:

```rust
for c in cards {
    let mut list = vec![c];
    hook::modify_merchant_card_creation_results(cx, &mut list)?;   // list is dropped
}
```

The hook runs (a clone is allocated) but the replacement is thrown away, so buying Molten/Toxic/Frozen
Egg at a merchant leaves the remaining cards un-upgraded. Wanted: write `list[0]` back to the entry
(`e.card = Some(list[0])`), as `populate_card_entry` already does. Affects `MoltenEgg`, `ToxicEgg`,
`FrozenEgg` (and any other `ModifyMerchantCardCreationResults` listener).

## 2. `card-reward-options-aliasing` — hooks see un-modified `CardCreationOptions`

C#: `CardCreationOptions.WithCardPools/WithFlags/WithCustomPool` mutate the object and return `this`.
`CardFactory.CreateForReward(player, blacklist, options)` does
`options = Hook.ModifyCardRewardCreationOptions(runState, player, options)`, and `DingyRug` answers with
`options.WithCardPools(...)`, i.e. it mutates the caller's object (the `CardReward.Options` itself). The
later `Hook.TryModifyCardRewardOptions(runState, player, list2, options, ...)` in
`CreateForReward(player, cardCount, options)` therefore passes the *modified* options.

Engine: `run/rewards.rs` `create_one_for_reward` clones the options before the hook, so
`try_modify_card_reward_options(cards, options)` (and the stored `CardReward::options`) keep the original pools.

Observable difference: `LastingCandy.TryModifyCardRewardOptions` reads `creationOptions.GetPossibleCards(player)`;
with Dingy Rug the C# candidates include colorless Powers, the engine's do not (different pool, so a
different `Rewards` rng pick). Wanted: let the modification persist, e.g.

```rust
fn create_one_for_reward(cx: &mut Cx, blacklist: &[CardId], options: &mut CardCreationOptions) -> R<CardUid>
pub fn create_for_reward(cx: &mut Cx, count: usize, options: &mut CardCreationOptions) -> R<Vec<CardUid>>
```

with `populate_card_reward` passing `&mut c.options` / `&mut c.reroll_options` (in C# both are the same
object when the reward was built with `new CardReward(options, n, player)`).

## 3. `merchant-potion-restock-cost` — one `Shops` rng draw missing when a potion slot is restocked

C#: `MerchantPotionEntry.RestockAfterPurchase` is `FillSlot(Array.Empty<PotionModel>()); CalcCost();` and
`FillSlot` itself ends with `CalcCost()`. With `TestMode.IsOff`, `CalcCost` draws
`PlayerRng.Shops.NextFloat(0.95f, 1.05f)`, so a restock draws the price **twice** (the second result is the price).

Engine: `run/shop.rs` `try_purchase`, `ShopEntryInfo::Potion` branch, calls `potion_cost` once. Wanted: a second
`potion_cost(cx.g, np)` whose result replaces the first. Only reachable with `TheCourier`
(`ShouldRefillMerchantEntry`).

## 4. `treasure-rewards-generated-twice`

C#: `TreasureRoom.DoExtraRewardsIfNeeded` does `RewardsCmd.GenerateForRoomEnd(player, this)` and then `Offer()`
on the same `RewardsSet`; `GenerateWithoutOffering` is guarded by `_isGenerated`, so rewards are populated and
`Hook.ModifyRewards(..., room)` runs once.

Engine: `run/treasure.rs` calls `rewards::generate(cx, Vec::new(), Some(&room))` and then
`rewards::offer_custom(cx, generated)`, which calls `generate` again with `room = None`: every reward is
populated a second time (a `GoldReward` re-draws its amount) and `TryModifyRewards` listeners run twice.
No relic of this package adds treasure-room rewards (`AmethystAubergine` requires a combat room), so this is
not visible here, but any listener that does will misbehave. Wanted: offer the already generated list
(`offer_generated`) instead of `offer_custom`.

## 5. `relic-is-allowed-at-neow-default` (minor)

C#: `RelicModel.IsAllowedAtNeow(player) => IsAllowed(player.RunState)`. Engine: `RelicBehavior::is_allowed_at_neow`
defaults to `true` instead of delegating to `is_allowed`. No difference for this package today (the
`TotalFloor < 41` rule always holds at Neow).

## 6. `relic-is-before-act3-treasure-chest` (convenience)

`RelicModel.IsBeforeAct3TreasureChest(runState)` (`TotalFloor < 41` in single player) is a static on the base
class used by 15 relics of this package and by relics of other packages. It is ported in
`helpers_relics_run.rs` (`is_before_act3_treasure_chest`); other relic packages cannot reach that file's
owner-specific helper by convention, so a `shared`/`run` function would avoid copies. Same for
`EggRelicHelper.UpgradeValidCards` and `RoomType.IsCombatRoom()`.
