// PORT-STATUS: stub
//! `ShriekPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShriekPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType, AllowNegative, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShriekPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool AllowNegative => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Stun));
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage > 0 && target.CurrentHp <= Amount)
//         {
//             Flash();
//             await CreatureCmd.Stun(Owner, ((TerrorEel)Owner.Monster).TerrorState.StateId);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShriekPower;

impl Hooks<PowerRef> for ShriekPower {}

impl PowerBehavior for ShriekPower {
    fn ported(&self) -> bool {
        false
    }
}
