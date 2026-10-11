// PORT-STATUS: done
//! `BowlbugsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/BowlbugsNormal.cs`
//
// Other overrides: Tags, RoomType, HasScene, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class BowlbugsNormal : EncounterModel
// {
//     private static readonly Dictionary<MonsterModel, int> _workerValidCounts = new Dictionary<MonsterModel, int>
//     {
//         {
//             ModelDb.Monster<BowlbugEgg>(),
//             1
//         },
//         {
//             ModelDb.Monster<BowlbugSilk>(),
//             1
//         },
//         {
//             ModelDb.Monster<BowlbugNectar>(),
//             1
//         }
//     };
//     private static readonly string[] _slotNames = new string[3] { "first", "middle", "last" };
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Workers);
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters
//     {
//         get
//         {
//             Dictionary<MonsterModel, int>.KeyCollection keys = _workerValidCounts.Keys;
//             int num = 0;
//             MonsterModel[] array = new MonsterModel[1 + keys.Count];
//             foreach (MonsterModel item in keys)
//             {
//                 array[num] = item;
//                 num++;
//             }
//             array[num] = ModelDb.Monster<BowlbugRock>();
//             return new _003C_003Ez__ReadOnlyArray<MonsterModel>(array);
//         }
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         List<MonsterModel> currentWorkers = new List<MonsterModel>();
//         int num = 1;
//         List<(MonsterModel, string)> list = new List<(MonsterModel, string)>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<(MonsterModel, string)> span = CollectionsMarshal.AsSpan(list);
//         int index = 0;
//         span[index] = (ModelDb.Monster<BowlbugRock>().ToMutable(), _slotNames[0]);
//         List<(MonsterModel, string)> list2 = list;
//         for (int i = 0; i < 2; i++)
//         {
//             List<MonsterModel> items = _workerValidCounts.Keys.Where((MonsterModel r) => currentWorkers.Count((MonsterModel c) => c == r) < _workerValidCounts[r]).ToList();
//             MonsterModel monsterModel = Rng.NextItem(items);
//             currentWorkers.Add(monsterModel);
//             list2.Add((monsterModel.ToMutable(), _slotNames[i + 1]));
//         }
//         return list2;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BowlbugsNormal;

/// `_workerValidCounts` (a `Dictionary` enumerated in insertion order).
const WORKER_VALID_COUNTS: [(MonsterId, usize); 3] = [(MonsterId::BowlbugEgg, 1), (MonsterId::BowlbugSilk, 1), (MonsterId::BowlbugNectar, 1)];
const SLOT_NAMES: [&str; 3] = ["first", "middle", "last"];

impl EncounterBehavior for BowlbugsNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let mut current_workers: Vec<MonsterId> = Vec::new();
        let mut list = vec![Spawn::at(MonsterId::BowlbugRock, SLOT_NAMES[0])];
        for i in 0..2 {
            let items: Vec<MonsterId> =
                WORKER_VALID_COUNTS.iter().filter(|(r, max)| current_workers.iter().filter(|c| *c == r).count() < *max).map(|(r, _)| *r).collect();
            let monster_model = rng.next_item(&items).expect("a worker");
            current_workers.push(monster_model);
            list.push(Spawn::at(monster_model, SLOT_NAMES[i + 1]));
        }
        list
    }
}
