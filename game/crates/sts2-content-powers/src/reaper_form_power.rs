// PORT-STATUS: stub
//! `ReaperFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReaperFormPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReaperFormPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer != null && (dealer == Owner || dealer.PetOwner?.Creature == Owner) && props.IsPoweredAttack() && result.TotalDamage > 0)
//         {
//             await PowerCmd.Apply<DoomPower>(choiceContext, target, result.TotalDamage * Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReaperFormPower;

impl Hooks<PowerRef> for ReaperFormPower {}

impl PowerBehavior for ReaperFormPower {
    fn ported(&self) -> bool {
        false
    }
}
