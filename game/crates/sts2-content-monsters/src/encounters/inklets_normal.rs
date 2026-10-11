// PORT-STATUS: done
//! `InkletsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/InkletsNormal.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class InkletsNormal : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Inklet>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         Inklet item = (Inklet)ModelDb.Monster<Inklet>().ToMutable();
//         Inklet inklet = (Inklet)ModelDb.Monster<Inklet>().ToMutable();
//         Inklet item2 = (Inklet)ModelDb.Monster<Inklet>().ToMutable();
//         inklet.MiddleInklet = true;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (item, null),
//             (inklet, null),
//             (item2, null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::inklet;

pub struct InkletsNormal;

impl EncounterBehavior for InkletsNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::Inklet), Spawn::new(MonsterId::Inklet).with(inklet::MIDDLE_INKLET, 1), Spawn::new(MonsterId::Inklet)]
    }
}
