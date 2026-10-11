// PORT-STATUS: stub
//! `FairyInABottle` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/FairyInABottle.cs`
//
// Hooks overridden in C#: ShouldDie, AfterPreventingDeath
// Other overrides: Rarity, Usage, TargetType, CanBeGeneratedInCombat, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class FairyInABottle : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.Automatic;
//     public override TargetType TargetType => TargetType.Self;
//     public override bool CanBeGeneratedInCombat => false;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.Heal(target, Math.Max((decimal)target.MaxHp * 0.3m, 1m));
//     }
//     public override bool ShouldDie(Creature creature)
//     {
//         if (creature != Owner.Creature)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterPreventingDeath(Creature creature)
//     {
//         await OnUseWrapper(new ThrowingPlayerChoiceContext(), creature);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FairyInABottle;

impl Hooks<PotionRef> for FairyInABottle {}

impl PotionBehavior for FairyInABottle {
    fn ported(&self) -> bool {
        false
    }
}
