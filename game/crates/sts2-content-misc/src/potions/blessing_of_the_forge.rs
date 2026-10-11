// PORT-STATUS: stub
//! `BlessingOfTheForge` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BlessingOfTheForge.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BlessingOfTheForge : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("e06e58"));
//         foreach (CardModel card in PileType.Hand.GetPile(Owner).Cards)
//         {
//             if (card.IsUpgradable)
//             {
//                 CardCmd.Upgrade(card);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlessingOfTheForge;

impl Hooks<PotionRef> for BlessingOfTheForge {}

impl PotionBehavior for BlessingOfTheForge {
    fn ported(&self) -> bool {
        false
    }
}
