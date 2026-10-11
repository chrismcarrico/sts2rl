// PORT-STATUS: done
//! `ConstructMenagerieNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ConstructMenagerieNormal.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ConstructMenagerieNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<PunchConstruct>(),
//         ModelDb.Monster<CubexConstruct>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (ModelDb.Monster<PunchConstruct>().ToMutable(), null),
//             (ModelDb.Monster<CubexConstruct>().ToMutable(), null),
//             (ModelDb.Monster<CubexConstruct>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ConstructMenagerieNormal;

impl EncounterBehavior for ConstructMenagerieNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::PunchConstruct), Spawn::new(MonsterId::CubexConstruct), Spawn::new(MonsterId::CubexConstruct)]
    }
}
