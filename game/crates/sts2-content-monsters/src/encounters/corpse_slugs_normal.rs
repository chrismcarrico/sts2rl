// PORT-STATUS: done
//! `CorpseSlugsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/CorpseSlugsNormal.cs`
//
// Other overrides: Tags, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class CorpseSlugsNormal : EncounterModel
// {
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Slugs);
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<CorpseSlug>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         int num = 3;
//         List<(MonsterModel, string)> list = new List<(MonsterModel, string)>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<(MonsterModel, string)> span = CollectionsMarshal.AsSpan(list);
//         int num2 = 0;
//         span[num2] = (ModelDb.Monster<CorpseSlug>().ToMutable(), null);
//         num2++;
//         span[num2] = (ModelDb.Monster<CorpseSlug>().ToMutable(), null);
//         num2++;
//         span[num2] = (ModelDb.Monster<CorpseSlug>().ToMutable(), null);
//         List<(MonsterModel, string)> list2 = list;
//         CorpseSlug.EnsureCorpseSlugsStartWithDifferentMoves(list2.Select(((MonsterModel, string) kvp) => kvp.Item1), Rng);
//         return list2;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::corpse_slug;

pub struct CorpseSlugsNormal;

impl EncounterBehavior for CorpseSlugsNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let mut list = vec![Spawn::new(MonsterId::CorpseSlug), Spawn::new(MonsterId::CorpseSlug), Spawn::new(MonsterId::CorpseSlug)];
        corpse_slug::ensure_corpse_slugs_start_with_different_moves(&mut list, rng);
        list
    }
}
