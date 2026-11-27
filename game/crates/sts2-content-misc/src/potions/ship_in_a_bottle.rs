// PORT-STATUS: done
//! `ShipInABottle` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/ShipInABottle.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class ShipInABottle : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(10m, ValueProp.Unpowered));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.GainBlock(target, DynamicVars.Block, null);
//         await PowerCmd.Apply<BlockNextTurnPower>(choiceContext, target, DynamicVars.Block.IntValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct ShipInABottle;

impl Hooks<PotionRef> for ShipInABottle {}

impl PotionBehavior for ShipInABottle {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        gain_block_potion_var(cx, target, PotionId::ShipInABottle, Var::Block)?;
        let amount = cx.potion_var(PotionId::ShipInABottle, Var::Block).trunc_i32();
        PowerCmd::apply(cx, PowerId::BlockNextTurnPower, target, Dec::from_i32(amount), Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
