// PORT-STATUS: stub
//! `SoulFyshBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SoulFyshBoss.cs`
//
// Other overrides: BossNodePath, CustomBgm, HasCustomBackground, BossNodeSpineResource, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SoulFyshBoss : EncounterModel
// {
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override string CustomBgm => "event:/music/act1_b_boss_soul_fysh";
//     protected override bool HasCustomBackground => true;
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     public override RoomType RoomType => RoomType.Boss;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<SoulFysh>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<SoulFysh>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SoulFyshBoss;

impl EncounterBehavior for SoulFyshBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
