// PORT-STATUS: stub
//! `OutbreakPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/OutbreakPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged
// Other overrides: Type, StackType, DisplayAmount, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class OutbreakPower : PowerModel
// {
//     private class Data
//     {
//         public int timesPoisoned;
//     }
//     public const int poisonThreshold = 3;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => GetInternalData<Data>().timesPoisoned;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (applier == Owner && !(amount <= 0m) && power is PoisonPower)
//         {
//             Data data = GetInternalData<Data>();
//             data.timesPoisoned++;
//             if (data.timesPoisoned >= 3)
//             {
//                 InvokeDisplayAmountChanged();
//                 Flash();
//                 await CreatureCmd.Damage(choiceContext, Owner.CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//                 data.timesPoisoned %= 3;
//             }
//             InvokeDisplayAmountChanged();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OutbreakPower;

impl Hooks<PowerRef> for OutbreakPower {}

impl PowerBehavior for OutbreakPower {
    fn ported(&self) -> bool {
        false
    }
}
