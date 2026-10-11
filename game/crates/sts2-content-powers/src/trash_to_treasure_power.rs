// PORT-STATUS: stub
//! `TrashToTreasurePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TrashToTreasurePower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TrashToTreasurePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (card.Type == CardType.Status && creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             for (int i = 0; i < Amount; i++)
//             {
//                 OrbModel orb = OrbModel.GetRandomOrb(Owner.Player.RunState.Rng.CombatOrbGeneration).ToMutable();
//                 await OrbCmd.Channel(new ThrowingPlayerChoiceContext(), orb, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TrashToTreasurePower;

impl Hooks<PowerRef> for TrashToTreasurePower {}

impl PowerBehavior for TrashToTreasurePower {
    fn ported(&self) -> bool {
        false
    }
}
