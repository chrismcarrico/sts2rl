// PORT-STATUS: done
//! `FlexPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/FlexPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class FlexPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(5m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         decimal baseValue = DynamicVars.Strength.BaseValue;
//         await PowerCmd.Apply<FlexPotionPower>(choiceContext, target, baseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlexPotion;

impl Hooks<PotionRef> for FlexPotion {}

impl PotionBehavior for FlexPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::FlexPotion, Var::StrengthPower);
        PowerCmd::apply(cx, PowerId::FlexPotionPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
