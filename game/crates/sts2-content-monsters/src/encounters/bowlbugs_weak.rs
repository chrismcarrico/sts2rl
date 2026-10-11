// PORT-STATUS: done
//! `BowlbugsWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/BowlbugsWeak.cs`
//
// Other overrides: RoomType, Tags, IsWeak, AllPossibleMonsters, HasScene, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class BowlbugsWeak : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Workers);
//     public override bool IsWeak => true;
//     private static MonsterModel[] Bugs => new MonsterModel[2]
//     {
//         ModelDb.Monster<BowlbugEgg>(),
//         ModelDb.Monster<BowlbugNectar>()
//     };
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => Bugs.Concat(new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<BowlbugRock>()));
//     public override bool HasScene => true;
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<BowlbugRock>().ToMutable(), "odd"),
//             (Rng.NextItem(Bugs).ToMutable(), "even")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BowlbugsWeak;

/// `Bugs`
const BUGS: [MonsterId; 2] = [MonsterId::BowlbugEgg, MonsterId::BowlbugNectar];

impl EncounterBehavior for BowlbugsWeak {
    fn generate_monsters(&self, _g: &Game, rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::BowlbugRock, "odd"), Spawn::at(rng.next_item(&BUGS).expect("a bug"), "even")]
    }
}
