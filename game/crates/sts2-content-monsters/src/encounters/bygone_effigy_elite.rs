// PORT-STATUS: stub
//! `BygoneEffigyElite` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/BygoneEffigyElite.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class BygoneEffigyElite : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Elite;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<BygoneEffigy>());
//     public override float GetCameraScaling()
//     {
//         return 0.88f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 50f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<BygoneEffigy>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BygoneEffigyElite;

impl EncounterBehavior for BygoneEffigyElite {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
