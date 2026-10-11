// PORT-STATUS: stub
//! `SlimesWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SlimesWeak.cs`
//
// Other overrides: RoomType, Tags, IsWeak, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SlimesWeak : EncounterModel
// {
//     private static readonly MonsterModel[] _smallSlimes = new MonsterModel[2]
//     {
//         ModelDb.Monster<LeafSlimeS>(),
//         ModelDb.Monster<TwigSlimeS>()
//     };
//     private static readonly MonsterModel[] _mediumSlimes = new MonsterModel[2]
//     {
//         ModelDb.Monster<LeafSlimeM>(),
//         ModelDb.Monster<TwigSlimeM>()
//     };
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Slimes);
//     public override bool IsWeak => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters
//     {
//         get
//         {
//             MonsterModel[] smallSlimes = _smallSlimes;
//             MonsterModel[] mediumSlimes = _mediumSlimes;
//             int num = 0;
//             MonsterModel[] array = new MonsterModel[smallSlimes.Length + mediumSlimes.Length];
//             ReadOnlySpan<MonsterModel> readOnlySpan = new ReadOnlySpan<MonsterModel>(smallSlimes);
//             readOnlySpan.CopyTo(new Span<MonsterModel>(array).Slice(num, readOnlySpan.Length));
//             num += readOnlySpan.Length;
//             ReadOnlySpan<MonsterModel> readOnlySpan2 = new ReadOnlySpan<MonsterModel>(mediumSlimes);
//             readOnlySpan2.CopyTo(new Span<MonsterModel>(array).Slice(num, readOnlySpan2.Length));
//             num += readOnlySpan2.Length;
//             return new _003C_003Ez__ReadOnlyArray<MonsterModel>(array);
//         }
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         List<(MonsterModel, string)> list = new List<(MonsterModel, string)>();
//         List<MonsterModel> list2 = _smallSlimes.ToList();
//         MonsterModel monsterModel = Rng.NextItem(list2);
//         list2.Remove(monsterModel);
//         MonsterModel monsterModel2 = Rng.NextItem(list2);
//         list.Add((monsterModel.ToMutable(), null));
//         list.Add((Rng.NextItem(_mediumSlimes).ToMutable(), null));
//         list.Add((monsterModel2.ToMutable(), null));
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlimesWeak;

impl EncounterBehavior for SlimesWeak {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
