// PORT-STATUS: done
//! `SpeedPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/SpeedPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class SpeedPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(5m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>());
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         decimal baseValue = DynamicVars.Dexterity.BaseValue;
//         await PowerCmd.Apply<SpeedPotionPower>(choiceContext, target, baseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpeedPotion;

impl Hooks<PotionRef> for SpeedPotion {}

impl PotionBehavior for SpeedPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::SpeedPotion, Var::DexterityPower);
        PowerCmd::apply(cx, PowerId::SpeedPotionPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
