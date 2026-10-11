// PORT-STATUS: stub
//! `MechaKnightElite` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/MechaKnightElite.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class MechaKnightElite : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Elite;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<MechaKnight>());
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
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<MechaKnight>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MechaKnightElite;

impl EncounterBehavior for MechaKnightElite {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
