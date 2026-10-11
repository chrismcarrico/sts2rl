// PORT-STATUS: stub
//! `FogmogNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/FogmogNormal.cs`
//
// Other overrides: RoomType, Slots, HasScene, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class FogmogNormal : EncounterModel
// {
//     public const string illusionSlot = "illusion";
//     public const string fogmogSlot = "fogmog";
//     public override RoomType RoomType => RoomType.Monster;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[2] { "illusion", "fogmog" });
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<Fogmog>(),
//         ModelDb.Monster<EyeWithTeeth>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<Fogmog>().ToMutable(), "fogmog"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FogmogNormal;

impl EncounterBehavior for FogmogNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
