// PORT-STATUS: stub
//! `ColossusPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ColossusPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ColossusPower : PowerModel
// {
//     private const string _damageDecreaseKey = "DamageDecrease";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("DamageDecrease", 0.5m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (dealer == null)
//         {
//             return 1m;
//         }
//         if (!dealer.HasPower<VulnerablePower>())
//         {
//             return 1m;
//         }
//         return DynamicVars["DamageDecrease"].BaseValue;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ColossusPower;

impl Hooks<PowerRef> for ColossusPower {}

impl PowerBehavior for ColossusPower {
    fn ported(&self) -> bool {
        false
    }
}
