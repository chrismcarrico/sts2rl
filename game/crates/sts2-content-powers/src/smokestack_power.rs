// PORT-STATUS: stub
//! `SmokestackPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SmokestackPower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SmokestackPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (card.Type == CardType.Status && creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SmokestackPower;

impl Hooks<PowerRef> for SmokestackPower {}

impl PowerBehavior for SmokestackPower {
    fn ported(&self) -> bool {
        false
    }
}
