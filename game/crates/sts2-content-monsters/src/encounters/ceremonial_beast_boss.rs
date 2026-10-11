// PORT-STATUS: stub
//! `CeremonialBeastBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/CeremonialBeastBoss.cs`
//
// Other overrides: RoomType, CustomBgm, HasCustomBackground, AllPossibleMonsters, ExtraAssetPaths, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class CeremonialBeastBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     public override string CustomBgm => "event:/music/act1_boss_ceremonial_beast";
//     protected override bool HasCustomBackground => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<CeremonialBeast>());
//     public override IEnumerable<string> ExtraAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(ModelDb.Affliction<Ringing>().OverlayPath);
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
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<CeremonialBeast>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CeremonialBeastBoss;

impl EncounterBehavior for CeremonialBeastBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
