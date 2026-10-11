// PORT-STATUS: done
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

// `PunchConstruct` belongs to another package and exports no slot constants yet; these follow the order in which
// the C# class declares the two fields (`_startsWithFastPunch`, `_startingHpReduction`).
/// `PunchConstruct.StartsWithFastPunch`
const PUNCH_CONSTRUCT_STARTS_WITH_FAST_PUNCH: usize = 0;
/// `PunchConstruct.StartingHpReduction`
const PUNCH_CONSTRUCT_STARTING_HP_REDUCTION: usize = 1;

impl EncounterBehavior for PunchOffEventEncounter {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        let first = Spawn::new(MonsterId::PunchConstruct).with(PUNCH_CONSTRUCT_STARTS_WITH_FAST_PUNCH, 1).with(PUNCH_CONSTRUCT_STARTING_HP_REDUCTION, rng.next_int_range(2, 10));
        let second = Spawn::new(MonsterId::PunchConstruct).with(PUNCH_CONSTRUCT_STARTING_HP_REDUCTION, rng.next_int_range(2, 10));
        vec![first, second]
    }
}
