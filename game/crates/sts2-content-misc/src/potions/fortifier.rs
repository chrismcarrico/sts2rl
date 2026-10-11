// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
}
