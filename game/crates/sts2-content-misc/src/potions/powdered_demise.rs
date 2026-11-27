// PORT-STATUS: done
//! `PowderedDemise` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PowderedDemise.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PowderedDemise : PotionModel
// {
//     private const string _demiseKey = "Demise";
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyEnemy;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Demise", 9m));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await PowerCmd.Apply<DemisePower>(choiceContext, target, DynamicVars["Demise"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PowderedDemise;

impl Hooks<PotionRef> for PowderedDemise {}

impl PotionBehavior for PowderedDemise {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::PowderedDemise, Var::Demise);
        PowerCmd::apply(cx, PowerId::DemisePower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
