// PORT-STATUS: done
//! `NibbitsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/NibbitsNormal.cs`
//
// Other overrides: Slots, RoomType, HasScene, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class NibbitsNormal : EncounterModel
// {
//     private const string _backSlot = "back";
//     private const string _frontSlot = "front";
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[2] { "front", "back" });
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Nibbit>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         Nibbit nibbit = (Nibbit)ModelDb.Monster<Nibbit>().ToMutable();
//         nibbit.IsFront = true;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (nibbit, "front"),
//             (ModelDb.Monster<Nibbit>().ToMutable(), "back")
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::nibbit;

pub struct NibbitsNormal;

impl EncounterBehavior for NibbitsNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::Nibbit, "front").with(nibbit::IS_FRONT, 1), Spawn::at(MonsterId::Nibbit, "back")]
    }
}
