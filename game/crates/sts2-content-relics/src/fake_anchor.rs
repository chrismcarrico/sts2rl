// PORT-STATUS: stub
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

impl Hooks<RelicRef> for FakeAnchor {}

impl RelicBehavior for FakeAnchor {
    fn ported(&self) -> bool {
        false
    }
}
