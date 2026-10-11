// PORT-STATUS: done
//! `KaiserCrabBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/KaiserCrabBoss.cs`
//
// Other overrides: BossNodePath, CustomBgm, HasCustomBackground, BossNodeSpineResource, RoomType, FullyCenterPlayers, Slots, HasScene, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class KaiserCrabBoss : EncounterModel
// {
//     public const string kaiserCrabCustomTrackName = "kaiser_crab_progress";
//     private const string _crusherSlot = "crusher";
//     private const string _rocketSlot = "rocket";
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override string CustomBgm => "event:/music/act2_boss_kaiser_crab";
//     protected override bool HasCustomBackground => true;
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     public override RoomType RoomType => RoomType.Boss;
//     public override bool FullyCenterPlayers => true;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[2] { "crusher", "rocket" });
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<Crusher>(),
//         ModelDb.Monster<Rocket>()
//     });
//     public override float GetCameraScaling()
//     {
//         return 0.75f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 35f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<Crusher>().ToMutable(), "crusher"),
//             (ModelDb.Monster<Rocket>().ToMutable(), "rocket")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KaiserCrabBoss;

impl EncounterBehavior for KaiserCrabBoss {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::Crusher, "crusher"), Spawn::at(MonsterId::Rocket, "rocket")]
    }
}
