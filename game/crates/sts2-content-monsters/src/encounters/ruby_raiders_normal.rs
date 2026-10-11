// PORT-STATUS: stub
//! `RubyRaidersNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/RubyRaidersNormal.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class RubyRaidersNormal : EncounterModel
// {
//     private static readonly Dictionary<MonsterModel, int> _raiderValidCounts = new Dictionary<MonsterModel, int>
//     {
//         {
//             ModelDb.Monster<AxeRubyRaider>(),
//             1
//         },
//         {
//             ModelDb.Monster<AssassinRubyRaider>(),
//             1
//         },
//         {
//             ModelDb.Monster<BruteRubyRaider>(),
//             1
//         },
//         {
//             ModelDb.Monster<CrossbowRubyRaider>(),
//             1
//         },
//         {
//             ModelDb.Monster<TrackerRubyRaider>(),
//             1
//         }
//     };
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => _raiderValidCounts.Keys;
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         List<MonsterModel> currentRaiders = new List<MonsterModel>();
//         List<(MonsterModel, string)> list = new List<(MonsterModel, string)>();
//         for (int i = 0; i < 3; i++)
//         {
//             List<MonsterModel> items = _raiderValidCounts.Keys.Where((MonsterModel r) => currentRaiders.Count((MonsterModel c) => c == r) < _raiderValidCounts[r]).ToList();
//             MonsterModel monsterModel = Rng.NextItem(items);
//             currentRaiders.Add(monsterModel);
//             list.Add((monsterModel.ToMutable(), null));
//         }
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RubyRaidersNormal;

impl EncounterBehavior for RubyRaidersNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
