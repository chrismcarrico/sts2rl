// PORT-STATUS: stub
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

impl EncounterBehavior for TunnelerNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
