// PORT-STATUS: stub
//! `TagTeamPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TagTeamPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayCount, AfterModifyingCardPlayCount
// Other overrides: Type, StackType, InstanceType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TagTeamPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override int DisplayAmount => 1;
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (card.Type != CardType.Attack)
//         {
//             return playCount;
//         }
//         if (card.Owner.Creature == Applier)
//         {
//             return playCount;
//         }
//         if (card.TargetType == TargetType.AnyEnemy && target != Owner)
//         {
//             return playCount;
//         }
//         TargetType targetType = card.TargetType;
//         if ((uint)(targetType - 2) > 1u)
//         {
//             return playCount;
//         }
//         return playCount + Amount;
//     }
//     public override async Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         await PowerCmd.Remove(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TagTeamPower;

impl Hooks<PowerRef> for TagTeamPower {}

impl PowerBehavior for TagTeamPower {
    fn ported(&self) -> bool {
        false
    }
}
