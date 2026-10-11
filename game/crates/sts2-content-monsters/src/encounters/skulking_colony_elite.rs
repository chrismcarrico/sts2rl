// PORT-STATUS: stub
//! `SkulkingColonyElite` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/SkulkingColonyElite.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class SkulkingColonyElite : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Elite;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<SkulkingColony>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<SkulkingColony>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SkulkingColonyElite;

impl EncounterBehavior for SkulkingColonyElite {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
