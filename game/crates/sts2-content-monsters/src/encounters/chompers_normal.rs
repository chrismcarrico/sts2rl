// PORT-STATUS: stub
//! `ChompersNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ChompersNormal.cs`
//
// Other overrides: Tags, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ChompersNormal : EncounterModel
// {
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Chomper);
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Chomper>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         Chomper item = (Chomper)ModelDb.Monster<Chomper>().ToMutable();
//         Chomper chomper = (Chomper)ModelDb.Monster<Chomper>().ToMutable();
//         chomper.ScreamFirst = true;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (item, null),
//             (chomper, null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChompersNormal;

impl EncounterBehavior for ChompersNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
