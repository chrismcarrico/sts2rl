// PORT-STATUS: done
//! `SeapunkNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SeapunkNormal.cs`
//
// Other overrides: RoomType, Tags, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SeapunkNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Seapunk);
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<Seapunk>(),
//         ModelDb.Monster<CalcifiedCultist>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<CalcifiedCultist>().ToMutable(), null),
//             (ModelDb.Monster<Seapunk>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SeapunkNormal;

impl EncounterBehavior for SeapunkNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::CalcifiedCultist), Spawn::new(MonsterId::Seapunk)]
    }
}
