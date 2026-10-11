// PORT-STATUS: done
//! `OvergrowthCrawlers` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/OvergrowthCrawlers.cs`
//
// Other overrides: RoomType, Tags, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class OvergrowthCrawlers : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlyArray<EncounterTag>(new EncounterTag[2]
//     {
//         EncounterTag.Shrinker,
//         EncounterTag.Crawler
//     });
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<ShrinkerBeetle>(),
//         ModelDb.Monster<FuzzyWurmCrawler>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<ShrinkerBeetle>().ToMutable(), null),
//             (ModelDb.Monster<FuzzyWurmCrawler>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OvergrowthCrawlers;

impl EncounterBehavior for OvergrowthCrawlers {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::ShrinkerBeetle), Spawn::new(MonsterId::FuzzyWurmCrawler)]
    }
}
