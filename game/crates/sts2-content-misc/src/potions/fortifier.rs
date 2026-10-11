// PORT-STATUS: done
//! `Fortifier` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/Fortifier.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class Fortifier : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.GainBlock(target, target.Block * 2, ValueProp.Unpowered, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fortifier;

impl Hooks<PotionRef> for Fortifier {}

impl PotionBehavior for Fortifier {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = Dec::from_i32(cx.creature(target).block * 2);
        CreatureCmd::gain_block(cx, target, amount, ValueProp::UNPOWERED, None)?;
        Ok(())
    }
}
