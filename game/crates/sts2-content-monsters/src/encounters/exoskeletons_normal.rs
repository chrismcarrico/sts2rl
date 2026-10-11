// PORT-STATUS: done
//! `ExoskeletonsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ExoskeletonsNormal.cs`
//
// Other overrides: Tags, Slots, RoomType, HasScene, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ExoskeletonsNormal : EncounterModel
// {
//     public const string firstSlot = "first";
//     public const string secondSlot = "second";
//     public const string thirdSlot = "third";
//     public const string fourthSlot = "fourth";
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Exoskeletons);
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[4] { "first", "second", "third", "fourth" });
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Exoskeleton>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[4]
//         {
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "first"),
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "second"),
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "third"),
//             (ModelDb.Monster<Exoskeleton>().ToMutable(), "fourth")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ExoskeletonsNormal;

impl EncounterBehavior for ExoskeletonsNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::Exoskeleton, "first"), Spawn::at(MonsterId::Exoskeleton, "second"), Spawn::at(MonsterId::Exoskeleton, "third"), Spawn::at(MonsterId::Exoskeleton, "fourth")]
    }
}
