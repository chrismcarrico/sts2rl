// PORT-STATUS: done
//! `FakeAnchor` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeAnchor.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: Rarity, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeAnchor : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(4m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task BeforeCombatStart()
//     {
//         Flash();
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeAnchor;

hooks! { impl Hooks<RelicRef> for FakeAnchor {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let block = cx.relic_var(RelicId::FakeAnchor, Var::Block);
        CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        Ok(())
    }
}}

impl RelicBehavior for FakeAnchor {}
