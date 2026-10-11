// PORT-STATUS: stub
//! `LivingFogNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/LivingFogNormal.cs`
//
// Other overrides: RoomType, HasScene, Slots, AllPossibleMonsters, ExtraAssetPaths, GetCameraScaling, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class LivingFogNormal : EncounterModel
// {
//     private const string _livingFogSlot = "livingFog";
//     private const string _bombSlotPrefix = "bomb";
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[6] { "bomb1", "bomb2", "bomb3", "bomb4", "bomb5", "livingFog" });
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<LivingFog>(),
//         ModelDb.Monster<GasBomb>()
//     });
//     public override IEnumerable<string> ExtraAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(ModelDb.Affliction<Smog>().OverlayPath);
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<LivingFog>().ToMutable(), "livingFog"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LivingFogNormal;

impl EncounterBehavior for LivingFogNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
