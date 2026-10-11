// PORT-STATUS: stub
//! `MysteriousKnight` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/MysteriousKnight.cs`
//
// Other overrides: AfterAddedToRoom
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public class MysteriousKnight : FlailKnight
// {
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 6m, Creature, null);
//         await PowerCmd.Apply<PlatingPower>(new ThrowingPlayerChoiceContext(), Creature, 6m, Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MysteriousKnight;

impl Hooks<CreatureId> for MysteriousKnight {}

impl MonsterBehavior for MysteriousKnight {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
