// PORT-STATUS: stub
//! `SicEmPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SicEmPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SicEmPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonStatic));
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer?.Monster is Osty osty && osty.Creature.PetOwner != null && Applier != null && osty.Creature.PetOwner.Creature == Applier && target == Owner)
//         {
//             await OstyCmd.Summon(choiceContext, dealer.PetOwner, Amount, this);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SicEmPower;

impl Hooks<PowerRef> for SicEmPower {}

impl PowerBehavior for SicEmPower {
    fn ported(&self) -> bool {
        false
    }
}
