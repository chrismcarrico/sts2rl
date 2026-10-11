// PORT-STATUS: stub
//! `PunchOffEventEncounter` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/PunchOffEventEncounter.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class PunchOffEventEncounter : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<PunchConstruct>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         PunchConstruct punchConstruct = (PunchConstruct)ModelDb.Monster<PunchConstruct>().ToMutable();
//         punchConstruct.StartsWithFastPunch = true;
//         punchConstruct.StartingHpReduction = Rng.NextInt(2, 10);
//         PunchConstruct punchConstruct2 = (PunchConstruct)ModelDb.Monster<PunchConstruct>().ToMutable();
//         punchConstruct2.StartingHpReduction = Rng.NextInt(2, 10);
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (punchConstruct, null),
//             (punchConstruct2, null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PunchOffEventEncounter;

impl EncounterBehavior for PunchOffEventEncounter {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
