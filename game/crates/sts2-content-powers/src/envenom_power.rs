// PORT-STATUS: stub
//! `EnvenomPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/EnvenomPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class EnvenomPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer == Owner && props.IsPoweredAttack() && result.UnblockedDamage > 0)
//         {
//             await PowerCmd.Apply<PoisonPower>(choiceContext, target, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EnvenomPower;

impl Hooks<PowerRef> for EnvenomPower {}

impl PowerBehavior for EnvenomPower {
    fn ported(&self) -> bool {
        false
    }
}
