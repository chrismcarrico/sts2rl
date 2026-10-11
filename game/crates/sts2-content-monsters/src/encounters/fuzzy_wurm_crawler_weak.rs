// PORT-STATUS: stub
//! `FuzzyWurmCrawlerWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/FuzzyWurmCrawlerWeak.cs`
//
// Other overrides: Tags, RoomType, IsWeak, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class FuzzyWurmCrawlerWeak : EncounterModel
// {
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Crawler);
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool IsWeak => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<FuzzyWurmCrawler>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<FuzzyWurmCrawler>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FuzzyWurmCrawlerWeak;

impl EncounterBehavior for FuzzyWurmCrawlerWeak {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
