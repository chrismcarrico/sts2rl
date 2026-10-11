// PORT-STATUS: stub
//! `TestSubjectBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TestSubjectBoss.cs`
//
// Other overrides: RoomType, BossNodePath, CustomBgm, BossNodeSpineResource, HasCustomBackground, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TestSubjectBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override string CustomBgm => "event:/music/act3_boss_test_subject";
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     protected override bool HasCustomBackground => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<TestSubject>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<TestSubject>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TestSubjectBoss;

impl EncounterBehavior for TestSubjectBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
