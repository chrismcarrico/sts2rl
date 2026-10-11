// PORT-STATUS: stub
//! `LagavulinMatriarchBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/LagavulinMatriarchBoss.cs`
//
// Other overrides: RoomType, HasCustomBackground, BossNodePath, BossNodeSpineResource, AllPossibleMonsters, GetCameraScaling, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class LagavulinMatriarchBoss : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Boss;
//     protected override bool HasCustomBackground => true;
//     public override string BossNodePath => "res://images/map/placeholder/" + Id.Entry.ToLowerInvariant() + "_icon";
//     public override MegaSkeletonDataResource? BossNodeSpineResource => null;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<LagavulinMatriarch>());
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<LagavulinMatriarch>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LagavulinMatriarchBoss;

impl EncounterBehavior for LagavulinMatriarchBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
