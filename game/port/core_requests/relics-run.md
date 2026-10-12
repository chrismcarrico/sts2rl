# Core requests: relics-run

All requests are closed. The run layer now writes a merchant card entry's replacement back after `UpdateEntries`
(`run/shop.rs`), passes the modified `CardCreationOptions` to `try_modify_card_reward_options` (`run/rewards.rs`),
offers treasure rewards once (`run/treasure.rs`), and `RelicBehavior::is_allowed_at_neow` delegates to `is_allowed`.
The potion-restock request was wrong (the C# prices a restocked potion once; see `port/review/STATUS.md`).
`RelicModel.IsBeforeAct3TreasureChest` is `run::is_before_act3_treasure_chest`.
