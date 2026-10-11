// PORT-STATUS: stub
//! `GlobeHeadNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/GlobeHeadNormal.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, ExtraAssetPaths, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class GlobeHeadNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<GlobeHead>());
//     public override IEnumerable<string> ExtraAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(ModelDb.Affliction<Galvanized>().OverlayPath);
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<GlobeHead>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GlobeHeadNormal;

impl EncounterBehavior for GlobeHeadNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
