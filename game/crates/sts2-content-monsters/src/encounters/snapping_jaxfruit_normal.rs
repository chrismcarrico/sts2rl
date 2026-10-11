// PORT-STATUS: done
//! `SnappingJaxfruitNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SnappingJaxfruitNormal.cs`
//
// Other overrides: RoomType, Tags, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SnappingJaxfruitNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Mushroom);
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<SnappingJaxfruit>(),
//         ModelDb.Monster<Flyconid>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<SnappingJaxfruit>().ToMutable(), null),
//             (ModelDb.Monster<Flyconid>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SnappingJaxfruitNormal;

impl EncounterBehavior for SnappingJaxfruitNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::SnappingJaxfruit), Spawn::new(MonsterId::Flyconid)]
    }
}
