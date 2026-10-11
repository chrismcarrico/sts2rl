// PORT-STATUS: stub
//! `KnowledgeDemonBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/KnowledgeDemonBoss.cs`
//
// Other overrides: RoomType, CustomBgm, BossNodePath, BossNodeSpineResource, AllPossibleMonsters, HasCustomBackground, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class KnowledgeDemonBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     public override string CustomBgm => "event:/music/act2_boss_knowledge_demon";
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<KnowledgeDemon>());
//     protected override bool HasCustomBackground => true;
//     public override float GetCameraScaling()
//     {
//         return 0.85f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 70f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<KnowledgeDemon>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KnowledgeDemonBoss;

impl EncounterBehavior for KnowledgeDemonBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
