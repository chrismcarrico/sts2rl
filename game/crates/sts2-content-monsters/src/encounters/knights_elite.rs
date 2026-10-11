// PORT-STATUS: done
//! `KnightsElite` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/KnightsElite.cs`
//
// Other overrides: RoomType, Tags, HasScene, ExtraAssetPaths, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class KnightsElite : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Elite;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Knights);
//     public override bool HasScene => true;
//     public override IEnumerable<string> ExtraAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(ModelDb.Affliction<Hexed>().OverlayPath);
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[3]
//     {
//         ModelDb.Monster<FlailKnight>(),
//         ModelDb.Monster<SpectralKnight>(),
//         ModelDb.Monster<MagiKnight>()
//     });
//     public override float GetCameraScaling()
//     {
//         return 0.87f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 50f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (ModelDb.Monster<FlailKnight>().ToMutable(), "first"),
//             (ModelDb.Monster<SpectralKnight>().ToMutable(), "second"),
//             (ModelDb.Monster<MagiKnight>().ToMutable(), "third")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KnightsElite;

impl EncounterBehavior for KnightsElite {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::FlailKnight, "first"), Spawn::at(MonsterId::SpectralKnight, "second"), Spawn::at(MonsterId::MagiKnight, "third")]
    }
}
