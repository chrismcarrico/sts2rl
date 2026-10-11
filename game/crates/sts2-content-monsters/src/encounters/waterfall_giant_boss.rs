// PORT-STATUS: stub
//! `WaterfallGiantBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/WaterfallGiantBoss.cs`
//
// Other overrides: RoomType, CustomBgm, HasCustomBackground, BossNodePath, BossNodeSpineResource, AllPossibleMonsters, GetCameraScaling, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class WaterfallGiantBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     public override string CustomBgm => "event:/music/act1_b_boss_waterfall_giant";
//     protected override bool HasCustomBackground => true;
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<WaterfallGiant>());
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<WaterfallGiant>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WaterfallGiantBoss;

impl EncounterBehavior for WaterfallGiantBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
