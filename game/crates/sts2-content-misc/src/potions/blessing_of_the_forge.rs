// PORT-STATUS: done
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
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        // The C# iterates the live hand; upgrading does not move cards, so a snapshot is equivalent.
        // MP: `PileType.Hand.GetPile(Owner)`: the potion owner's hand.
        let hand: Vec<CardUid> = cx.pc(cx.owner(_me)).hand.clone();
        for card in hand {
            if cx.card(card).is_upgradable() {
                CardCmd::upgrade(cx.g, card);
            }
        }
        Ok(())
    }
}
