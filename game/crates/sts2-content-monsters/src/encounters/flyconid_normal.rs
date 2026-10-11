// PORT-STATUS: done
//! `FlyconidNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/FlyconidNormal.cs`
//
// Other overrides: RoomType, Tags, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class FlyconidNormal : EncounterModel
// {
//     private static readonly MonsterModel[] _mediumSlimes = new MonsterModel[2]
//     {
//         ModelDb.Monster<LeafSlimeM>(),
//         ModelDb.Monster<TwigSlimeM>()
//     };
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlyArray<EncounterTag>(new EncounterTag[2]
//     {
//         EncounterTag.Mushroom,
//         EncounterTag.Slimes
//     });
//     public override IEnumerable<MonsterModel> AllPossibleMonsters
//     {
//         get
//         {
//             MonsterModel monsterModel = ModelDb.Monster<Flyconid>();
//             MonsterModel[] mediumSlimes = _mediumSlimes;
//             int num = 0;
//             MonsterModel[] array = new MonsterModel[1 + mediumSlimes.Length];
//             array[num] = monsterModel;
//             num++;
//             ReadOnlySpan<MonsterModel> readOnlySpan = new ReadOnlySpan<MonsterModel>(mediumSlimes);
//             readOnlySpan.CopyTo(new Span<MonsterModel>(array).Slice(num, readOnlySpan.Length));
//             num += readOnlySpan.Length;
//             return new _003C_003Ez__ReadOnlyArray<MonsterModel>(array);
//         }
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (Rng.NextItem(_mediumSlimes).ToMutable(), null),
//             (ModelDb.Monster<Flyconid>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FlyconidNormal;

/// `_mediumSlimes`
const MEDIUM_SLIMES: [MonsterId; 2] = [MonsterId::LeafSlimeM, MonsterId::TwigSlimeM];

impl EncounterBehavior for FlyconidNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(rng.next_item(&MEDIUM_SLIMES).expect("medium slime")), Spawn::new(MonsterId::Flyconid)]
    }
}
