// PORT-STATUS: stub
//! `PillarOfCreationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PillarOfCreationPower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PillarOfCreationPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PillarOfCreationPower;

impl Hooks<PowerRef> for PillarOfCreationPower {}

impl PowerBehavior for PillarOfCreationPower {
    fn ported(&self) -> bool {
        false
    }
}
