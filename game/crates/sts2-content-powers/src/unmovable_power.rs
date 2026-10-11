// PORT-STATUS: stub
//! `UnmovablePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/UnmovablePower.cs`
//
// Hooks overridden in C#: ModifyBlockMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class UnmovablePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (target.IsMonster)
//         {
//             return 1m;
//         }
//         if (!props.IsCardOrMonsterMove())
//         {
//             return 1m;
//         }
//         if (cardSource != null && cardSource.Owner.Creature != Owner)
//         {
//             return 1m;
//         }
//         int num = CombatManager.Instance.History.Entries.OfType<BlockGainedEntry>().Count((BlockGainedEntry e) => e.HappenedThisTurn(CombatState) && e.Actor == target && e.Props.IsCardOrMonsterMove() && e.CardPlay != cardPlay);
//         if (num >= Amount)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UnmovablePower;

impl Hooks<PowerRef> for UnmovablePower {}

impl PowerBehavior for UnmovablePower {
    fn ported(&self) -> bool {
        false
    }
}
