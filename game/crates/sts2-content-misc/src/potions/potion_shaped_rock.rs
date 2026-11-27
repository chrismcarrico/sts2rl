// PORT-STATUS: done
//! `PotionShapedRock` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PotionShapedRock.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PotionShapedRock : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Token;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyEnemy;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(15m, ValueProp.Unpowered));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.Damage(choiceContext, target, DynamicVars.Damage, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct PotionShapedRock;

impl Hooks<PotionRef> for PotionShapedRock {}

impl PotionBehavior for PotionShapedRock {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let (damage, props) = potion_var_with_props(PotionId::PotionShapedRock, Var::Damage);
        CreatureCmd::damage_one(cx, target, damage, props, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
