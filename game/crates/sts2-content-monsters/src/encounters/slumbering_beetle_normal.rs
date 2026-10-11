// PORT-STATUS: done
//! `SlumberingBeetleNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SlumberingBeetleNormal.cs`
//
// Other overrides: Tags, RoomType, AllPossibleMonsters, HasScene, GenerateMonsters, GetCameraScaling, GetCameraOffset
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SlumberingBeetleNormal : EncounterModel
// {
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Workers);
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[3]
//     {
//         ModelDb.Monster<BowlbugRock>(),
//         ModelDb.Monster<SlumberingBeetle>(),
//         ModelDb.Monster<BowlbugSilk>()
//     });
//     public override bool HasScene => true;
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (ModelDb.Monster<BowlbugRock>().ToMutable(), "first"),
//             (ModelDb.Monster<BowlbugSilk>().ToMutable(), "second"),
//             (ModelDb.Monster<SlumberingBeetle>().ToMutable(), "third")
//         });
//     }
//     public override float GetCameraScaling()
//     {
//         return 0.85f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return new Vector2(0f, 50f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlumberingBeetleNormal;

impl EncounterBehavior for SlumberingBeetleNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::BowlbugRock, "first"), Spawn::at(MonsterId::BowlbugSilk, "second"), Spawn::at(MonsterId::SlumberingBeetle, "third")]
    }
}
