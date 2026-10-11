// PORT-STATUS: stub
//! `SuckPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SuckPower.cs`
//
// Hooks overridden in C#: AfterAttack
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SuckPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (command.Attacker != Owner || command.TargetSide == Owner.Side || !command.DamageProps.IsPoweredAttack())
//         {
//             return;
//         }
//         List<List<DamageResult>> list = command.Results.ToList();
//         int num = 0;
//         foreach (List<DamageResult> item in list)
//         {
//             List<DamageResult> list2 = item.Where((DamageResult r) => r.Receiver.IsPet).ToList();
//             foreach (DamageResult petHit in list2)
//             {
//                 item.RemoveAll((DamageResult r) => r.Receiver == petHit.Receiver.PetOwner?.Creature);
//             }
//             if (item.Any((DamageResult r) => r.UnblockedDamage > 0))
//             {
//                 num++;
//             }
//         }
//         if (num > 0)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, Amount * num, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SuckPower;

impl Hooks<PowerRef> for SuckPower {}

impl PowerBehavior for SuckPower {
    fn ported(&self) -> bool {
        false
    }
}
