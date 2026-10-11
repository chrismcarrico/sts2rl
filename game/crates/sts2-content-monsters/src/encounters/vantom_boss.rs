// PORT-STATUS: stub
//! `VantomBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/VantomBoss.cs`
//
// Other overrides: RoomType, BossNodePath, BossNodeSpineResource, HasCustomBackground, CustomBgm, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class VantomBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     protected override bool HasCustomBackground => true;
//     public override string CustomBgm => "event:/music/act1_boss_vantom";
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Vantom>());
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
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<Vantom>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VantomBoss;

impl EncounterBehavior for VantomBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
