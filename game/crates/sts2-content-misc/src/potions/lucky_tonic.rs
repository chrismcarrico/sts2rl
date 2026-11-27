// PORT-STATUS: done
//! `LuckyTonic` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/LuckyTonic.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class LuckyTonic : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<BufferPower>(1m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<BufferPower>());
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await PowerCmd.Apply<BufferPower>(choiceContext, target, DynamicVars["BufferPower"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LuckyTonic;

impl Hooks<PotionRef> for LuckyTonic {}

impl PotionBehavior for LuckyTonic {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::LuckyTonic, Var::BufferPower);
        PowerCmd::apply(cx, PowerId::BufferPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
