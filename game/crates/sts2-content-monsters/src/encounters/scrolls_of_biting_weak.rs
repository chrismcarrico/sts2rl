// PORT-STATUS: stub
//! `ScrollsOfBitingWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ScrollsOfBitingWeak.cs`
//
// Other overrides: RoomType, IsWeak, Tags, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ScrollsOfBitingWeak : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool IsWeak => true;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Scrolls);
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<ScrollOfBiting>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         ScrollOfBiting scrollOfBiting = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         ScrollOfBiting scrollOfBiting2 = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         ScrollOfBiting scrollOfBiting3 = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         int num = (scrollOfBiting.StarterMoveIdx = Rng.NextInt(3));
//         scrollOfBiting2.StarterMoveIdx = (num + 1) % 3;
//         scrollOfBiting3.StarterMoveIdx = (num + 2) % 3;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (scrollOfBiting, null),
//             (scrollOfBiting2, null),
//             (scrollOfBiting3, null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ScrollsOfBitingWeak;

impl EncounterBehavior for ScrollsOfBitingWeak {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
