// PORT-STATUS: done
//! `ScrollsOfBitingNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ScrollsOfBitingNormal.cs`
//
// Other overrides: RoomType, Tags, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ScrollsOfBitingNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Scrolls);
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<ScrollOfBiting>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         ScrollOfBiting scrollOfBiting = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         ScrollOfBiting scrollOfBiting2 = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         ScrollOfBiting scrollOfBiting3 = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         ScrollOfBiting scrollOfBiting4 = (ScrollOfBiting)ModelDb.Monster<ScrollOfBiting>().ToMutable();
//         int num = (scrollOfBiting.StarterMoveIdx = Rng.NextInt(3));
//         scrollOfBiting2.StarterMoveIdx = (num + 1) % 3;
//         scrollOfBiting3.StarterMoveIdx = (num + 2) % 3;
//         scrollOfBiting4.StarterMoveIdx = 2;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[4]
//         {
//             (scrollOfBiting, null),
//             (scrollOfBiting2, null),
//             (scrollOfBiting3, null),
//             (scrollOfBiting4, null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::scroll_of_biting;

pub struct ScrollsOfBitingNormal;

impl EncounterBehavior for ScrollsOfBitingNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let num = rng.next_int(3);
        vec![
            Spawn::new(MonsterId::ScrollOfBiting).with(scroll_of_biting::STARTER_MOVE_IDX, num),
            Spawn::new(MonsterId::ScrollOfBiting).with(scroll_of_biting::STARTER_MOVE_IDX, (num + 1) % 3),
            Spawn::new(MonsterId::ScrollOfBiting).with(scroll_of_biting::STARTER_MOVE_IDX, (num + 2) % 3),
            Spawn::new(MonsterId::ScrollOfBiting).with(scroll_of_biting::STARTER_MOVE_IDX, 2),
        ]
    }
}
