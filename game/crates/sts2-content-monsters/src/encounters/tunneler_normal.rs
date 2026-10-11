// PORT-STATUS: done
//! `TunnelerNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TunnelerNormal.cs`
//
// Other overrides: Tags, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TunnelerNormal : EncounterModel
// {
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlyArray<EncounterTag>(new EncounterTag[2]
//     {
//         EncounterTag.Burrower,
//         EncounterTag.Chomper
//     });
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<Tunneler>(),
//         ModelDb.Monster<Chomper>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         Chomper chomper = (Chomper)ModelDb.Monster<Chomper>().ToMutable();
//         chomper.ScreamFirst = true;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (chomper, null),
//             (ModelDb.Monster<Tunneler>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TunnelerNormal;

// `Chomper` belongs to another package and exports no slot constant yet; its only encounter-set field takes slot 0.
/// `Chomper.ScreamFirst`
const CHOMPER_SCREAM_FIRST: usize = 0;

impl EncounterBehavior for TunnelerNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::Chomper).with(CHOMPER_SCREAM_FIRST, 1), Spawn::new(MonsterId::Tunneler)]
    }
}
