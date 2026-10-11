// PORT-STATUS: stub
//! `MysteriousKnightEventEncounter` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/MysteriousKnightEventEncounter.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class MysteriousKnightEventEncounter : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<MysteriousKnight>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<MysteriousKnight>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MysteriousKnightEventEncounter;

impl EncounterBehavior for MysteriousKnightEventEncounter {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
