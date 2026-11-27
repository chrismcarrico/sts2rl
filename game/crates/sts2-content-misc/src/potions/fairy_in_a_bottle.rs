// PORT-STATUS: done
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

/// `OnUse`
fn on_use(cx: &mut Cx, target: Option<CreatureId>) -> R {
    // PotionModel.AssertValidForTargetedPotion(target)
    let target = target.expect("target");
    let amount = (Dec::from_i32(cx.creature(target).max_hp) * dec!(0.3)).max(Dec::ONE);
    CreatureCmd::heal(cx, target, amount)
}

hooks! { impl Hooks<PotionRef> for FairyInABottle {
    fn should_die(&self, g: &Game, _me: PotionRef, creature: CreatureId) -> bool {
        if creature != g.owner_creature(_me) {
            return true;
        }
        false
    }

    fn after_preventing_death(&self, cx: &mut Cx, me: PotionRef, creature: CreatureId) -> R {
        // `await OnUseWrapper(new ThrowingPlayerChoiceContext(), creature)`
        PotionCmd::on_use_wrapper(cx, me, Some(creature))
    }
}}

impl PotionBehavior for FairyInABottle {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        on_use(cx, target)
    }
}
