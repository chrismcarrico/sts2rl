// PORT-STATUS: stub
//! `Glitter` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Glitter.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Glitter : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Glam>();
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         Glam glam = ModelDb.Enchantment<Glam>();
//         foreach (CardCreationResult cardReward in cardRewards)
//         {
//             CardModel card = cardReward.Card;
//             if (glam.CanEnchant(card))
//             {
//                 CardModel card2 = Owner.RunState.CloneCard(card);
//                 CardCmd.Enchant<Glam>(card2, 1m);
//                 cardReward.ModifyCard(card2, this);
//             }
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Glitter;

impl Hooks<RelicRef> for Glitter {}

impl RelicBehavior for Glitter {
    fn ported(&self) -> bool {
        false
    }
}
