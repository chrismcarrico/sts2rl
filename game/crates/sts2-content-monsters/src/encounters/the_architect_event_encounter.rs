// PORT-STATUS: stub
//! `TheArchitectEventEncounter` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TheArchitectEventEncounter.cs`
//
// Other overrides: HasCustomBackground, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public class TheArchitectEventEncounter : EncounterModel
// {
//     protected override bool HasCustomBackground => true;
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Architect>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<Architect>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheArchitectEventEncounter;

impl EncounterBehavior for TheArchitectEventEncounter {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
