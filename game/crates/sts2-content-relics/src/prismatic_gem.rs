// PORT-STATUS: stub
//! `PrismaticGem` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PrismaticGem.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, ModifyCardRewardCreationOptions
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PrismaticGem : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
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
//         if (options.CustomCardPool != null)
//         {
//             return options;
//         }
//         if (options.CardPools.All((CardPoolModel p) => p.IsColorless))
//         {
//             return options;
//         }
//         IEnumerable<CardPoolModel> pools = player.UnlockState.CharacterCardPools.Union(options.CardPools);
//         return options.WithCardPools(pools, options.CardPoolFilter);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PrismaticGem;

impl Hooks<RelicRef> for PrismaticGem {}

impl RelicBehavior for PrismaticGem {
    fn ported(&self) -> bool {
        false
    }
}
