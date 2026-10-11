// PORT-STATUS: done
//! `SlimesNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SlimesNormal.cs`
//
// Other overrides: RoomType, Tags, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SlimesNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Slimes);
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[4]
//     {
//         ModelDb.Monster<LeafSlimeS>(),
//         ModelDb.Monster<TwigSlimeS>(),
//         ModelDb.Monster<TwigSlimeM>(),
//         ModelDb.Monster<LeafSlimeM>()
//     });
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
//         bool flag = Rng.NextBool();
//         MonsterModel monsterModel = (flag ? ((MonsterModel)ModelDb.Monster<LeafSlimeS>()) : ((MonsterModel)ModelDb.Monster<TwigSlimeS>()));
//         MonsterModel monsterModel2 = (flag ? ((MonsterModel)ModelDb.Monster<TwigSlimeS>()) : ((MonsterModel)ModelDb.Monster<LeafSlimeS>()));
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[4]
//         {
//             (ModelDb.Monster<TwigSlimeM>().ToMutable(), null),
//             (ModelDb.Monster<LeafSlimeM>().ToMutable(), null),
//             (monsterModel.ToMutable(), null),
//             (monsterModel2.ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlimesNormal;

impl EncounterBehavior for SlimesNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let flag = rng.next_bool();
        let first = if flag { MonsterId::LeafSlimeS } else { MonsterId::TwigSlimeS };
        let second = if flag { MonsterId::TwigSlimeS } else { MonsterId::LeafSlimeS };
        vec![Spawn::new(MonsterId::TwigSlimeM), Spawn::new(MonsterId::LeafSlimeM), Spawn::new(first), Spawn::new(second)]
    }
}
