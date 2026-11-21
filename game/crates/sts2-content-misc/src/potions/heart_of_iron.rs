// PORT-STATUS: done
//! `HeartOfIron` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/HeartOfIron.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class HeartOfIron : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PlatingPower>(7m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<PlatingPower>(),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await PowerCmd.Apply<PlatingPower>(choiceContext, target, DynamicVars["PlatingPower"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HeartOfIron;

impl Hooks<PotionRef> for HeartOfIron {}

impl PotionBehavior for HeartOfIron {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::HeartOfIron, Var::PlatingPower);
        PowerCmd::apply(cx, PowerId::PlatingPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
