// PORT-STATUS: stub
//! `BlockPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BlockPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BlockPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(12m, ValueProp.Unpowered));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.GainBlock(target, DynamicVars.Block, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BlockPotion;

impl Hooks<PotionRef> for BlockPotion {}

impl PotionBehavior for BlockPotion {
    fn ported(&self) -> bool {
        false
    }
}
