// PORT-STATUS: stub
//! `AeonglassBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/AeonglassBoss.cs`
//
// Other overrides: RoomType, BossNodeSpineResource, BossNodePath, CustomBgm, HasCustomBackground, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class AeonglassBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override string CustomBgm => "event:/music/act3_boss_queen";
//     protected override bool HasCustomBackground => false;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Aeonglass>());
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 60f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<Aeonglass>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AeonglassBoss;

impl EncounterBehavior for AeonglassBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
