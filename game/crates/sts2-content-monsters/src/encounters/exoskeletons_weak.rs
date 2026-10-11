// PORT-STATUS: done
//! `ExoskeletonsWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ExoskeletonsWeak.cs`
//
// Other overrides: IsWeak, Tags, Slots, HasScene, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ExoskeletonsWeak : EncounterModel
// {
//     public override bool IsWeak => true;
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Exoskeletons);
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[3] { "first", "second", "third" });
//     public override bool HasScene => true;
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Exoskeleton>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[3]
//         {
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "first"),
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "second"),
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "third")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ExoskeletonsWeak;

impl EncounterBehavior for ExoskeletonsWeak {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::Exoskeleton, "first"), Spawn::at(MonsterId::Exoskeleton, "second"), Spawn::at(MonsterId::Exoskeleton, "third")]
    }
}
