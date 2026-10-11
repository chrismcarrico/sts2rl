// PORT-STATUS: done
//! `CultistsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/CultistsNormal.cs`
//
// Other overrides: RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class CultistsNormal : EncounterModel
// {
//     private static readonly MonsterModel[] _cultists = new MonsterModel[2]
//     {
//         ModelDb.Monster<CalcifiedCultist>(),
//         ModelDb.Monster<DampCultist>()
//     };
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => _cultists;
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<CalcifiedCultist>().ToMutable(), null),
//             (ModelDb.Monster<DampCultist>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CultistsNormal;

impl EncounterBehavior for CultistsNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::CalcifiedCultist), Spawn::new(MonsterId::DampCultist)]
    }
}
