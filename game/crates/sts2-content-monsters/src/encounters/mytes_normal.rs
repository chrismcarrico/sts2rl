// PORT-STATUS: done
//! `MytesNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/MytesNormal.cs`
//
// Other overrides: Slots, RoomType, HasScene, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class MytesNormal : EncounterModel
// {
//     public const string firstSlot = "first";
//     public const string secondSlot = "second";
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[2] { "first", "second" });
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Myte>());
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 50f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<Myte>().ToMutable(), "first"),
//             (ModelDb.Monster<Myte>().ToMutable(), "second")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MytesNormal;

impl EncounterBehavior for MytesNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::Myte, "first"), Spawn::at(MonsterId::Myte, "second")]
    }
}
