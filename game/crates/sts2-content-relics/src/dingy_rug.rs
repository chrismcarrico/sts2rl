// PORT-STATUS: done
//! `DingyRug` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DingyRug.cs`
//
// Hooks overridden in C#: ModifyCardRewardCreationOptions
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DingyRug : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override CardCreationOptions ModifyCardRewardCreationOptions(Player player, CardCreationOptions options)
//     {
//         if (Owner != player)
//         {
//             return options;
//         }
//         if (options.Flags.HasFlag(CardCreationFlags.NoCardPoolModifications))
//         {
//             return options;
//         }
//         if (!options.Flags.HasFlag(CardCreationFlags.IsCardReward))
//         {
//             return options;
//         }
//         if (options.CardPools.Contains(ModelDb.CardPool<ColorlessCardPool>()))
//         {
//             return options;
//         }
//         if (options.CustomCardPool != null)
//         {
//             return options;
//         }
//         return options.WithCardPools(options.CardPools.ToList().Concat(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(ModelDb.CardPool<ColorlessCardPool>())), options.CardPoolFilter);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DingyRug;

hooks! { impl Hooks<RelicRef> for DingyRug {
    fn modify_card_reward_creation_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut CardCreationOptions) -> R {
        // MP: `if (Owner != player) return options;`
        if cx.owner(me) != player {
            return Ok(());
        }
        if options.flags.contains(CardCreationFlags::NO_CARD_POOL_MODIFICATIONS) {
            return Ok(());
        }
        if !options.flags.contains(CardCreationFlags::IS_CARD_REWARD) {
            return Ok(());
        }
        if options.card_pools.contains(&CardPoolId::ColorlessCardPool) {
            return Ok(());
        }
        if options.custom_pool.is_some() {
            return Ok(());
        }
        let mut pools = options.card_pools.clone();
        pools.push(CardPoolId::ColorlessCardPool);
        let filter = options.filter;
        *options = options.clone().with_card_pools(pools, filter);
        Ok(())
    }
}}

impl RelicBehavior for DingyRug {}
