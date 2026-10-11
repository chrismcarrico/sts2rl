// PORT-STATUS: done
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

/// `_raiderValidCounts` (keys in insertion order, with the allowed count of each).
const RAIDER_VALID_COUNTS: [(MonsterId, usize); 5] = [
    (MonsterId::AxeRubyRaider, 1),
    (MonsterId::AssassinRubyRaider, 1),
    (MonsterId::BruteRubyRaider, 1),
    (MonsterId::CrossbowRubyRaider, 1),
    (MonsterId::TrackerRubyRaider, 1),
];

impl EncounterBehavior for RubyRaidersNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let mut current_raiders: Vec<MonsterId> = Vec::new();
        let mut list = Vec::new();
        for _ in 0..3 {
            let items: Vec<MonsterId> =
                RAIDER_VALID_COUNTS.iter().filter(|(r, max)| current_raiders.iter().filter(|c| *c == r).count() < *max).map(|(r, _)| *r).collect();
            let monster = rng.next_item(&items).expect("a raider");
            current_raiders.push(monster);
            list.push(Spawn::new(monster));
        }
        list
    }
}
