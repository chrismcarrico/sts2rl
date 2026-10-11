// PORT-STATUS: stub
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

impl Hooks<RelicRef> for DingyRug {}

impl RelicBehavior for DingyRug {
    fn ported(&self) -> bool {
        false
    }
}
