// PORT-STATUS: done
//! `TwoTailedRatsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TwoTailedRatsNormal.cs`
//
// Other overrides: HasScene, Slots, RoomType, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TwoTailedRatsNormal : EncounterModel
// {
//     public override bool HasScene => true;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[5] { "first", "second", "third", "fourth", "fifth" });
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<TwoTailedRat>());
//     public override float GetCameraScaling()
//     {
//         return 0.85f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 25f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         TwoTailedRat twoTailedRat = (TwoTailedRat)ModelDb.Monster<TwoTailedRat>().ToMutable();
//         TwoTailedRat twoTailedRat2 = (TwoTailedRat)ModelDb.Monster<TwoTailedRat>().ToMutable();
//         TwoTailedRat twoTailedRat3 = (TwoTailedRat)ModelDb.Monster<TwoTailedRat>().ToMutable();
//         int num = (twoTailedRat.StarterMoveIndex = Rng.NextInt(3));
//         twoTailedRat2.StarterMoveIndex = (num + 1) % 3;
//         twoTailedRat3.StarterMoveIndex = (num + 2) % 3;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (twoTailedRat, Slots[2]),
//             (twoTailedRat2, Slots[3]),
//             (twoTailedRat3, Slots[4])
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::two_tailed_rat;

pub struct TwoTailedRatsNormal;

impl EncounterBehavior for TwoTailedRatsNormal {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let slots = EncounterId::TwoTailedRatsNormal.def().slots;
        let num = rng.next_int(3);
        // The monster's slot stores `StarterMoveIndex + 1` (0 is the C# default of -1).
        vec![
            Spawn::at(MonsterId::TwoTailedRat, slots[2]).with(two_tailed_rat::STARTER_MOVE_INDEX_PLUS_ONE, num + 1),
            Spawn::at(MonsterId::TwoTailedRat, slots[3]).with(two_tailed_rat::STARTER_MOVE_INDEX_PLUS_ONE, (num + 1) % 3 + 1),
            Spawn::at(MonsterId::TwoTailedRat, slots[4]).with(two_tailed_rat::STARTER_MOVE_INDEX_PLUS_ONE, (num + 2) % 3 + 1),
        ]
    }
}
