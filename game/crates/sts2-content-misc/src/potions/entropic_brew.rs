// PORT-STATUS: stub
//! `EntropicBrew` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/EntropicBrew.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class EntropicBrew : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.AnyTime;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         while (Owner.HasOpenPotionSlots)
//         {
//             PotionModel potion = PotionFactory.CreateRandomPotionOutOfCombat(Owner, Owner.RunState.Rng.CombatPotionGeneration).ToMutable();
//             if (!(await PotionCmd.TryToProcure(potion, Owner)).success)
//             {
//                 break;
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EntropicBrew;

impl Hooks<PotionRef> for EntropicBrew {}

impl PotionBehavior for EntropicBrew {
    fn ported(&self) -> bool {
        false
    }
}
