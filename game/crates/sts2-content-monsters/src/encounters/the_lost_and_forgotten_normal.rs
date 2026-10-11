// PORT-STATUS: done
//! `TheLostAndForgottenNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TheLostAndForgottenNormal.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TheLostAndForgottenNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<TheLost>(),
//         ModelDb.Monster<TheForgotten>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<TheLost>().ToMutable(), null),
//             (ModelDb.Monster<TheForgotten>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheLostAndForgottenNormal;

impl EncounterBehavior for TheLostAndForgottenNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::TheLost), Spawn::new(MonsterId::TheForgotten)]
    }
}
