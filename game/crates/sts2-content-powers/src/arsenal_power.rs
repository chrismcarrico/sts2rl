// PORT-STATUS: stub
//! `ArsenalPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ArsenalPower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ArsenalPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ArsenalPower;

impl Hooks<PowerRef> for ArsenalPower {}

impl PowerBehavior for ArsenalPower {
    fn ported(&self) -> bool {
        false
    }
}
