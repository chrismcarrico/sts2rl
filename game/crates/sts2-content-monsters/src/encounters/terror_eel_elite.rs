// PORT-STATUS: stub
//! `TerrorEelElite` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TerrorEelElite.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GetCameraScaling, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TerrorEelElite : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Elite;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<TerrorEel>());
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<TerrorEel>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TerrorEelElite;

impl EncounterBehavior for TerrorEelElite {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
