// PORT-STATUS: stub
//! `AxebotsNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/AxebotsNormal.cs`
//
// Other overrides: Slots, HasScene, RoomType, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class AxebotsNormal : EncounterModel
// {
//     private const string _frontSlot = "front";
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlySingleElementList<string>("front");
//     public override bool HasScene => true;
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Axebot>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<Axebot>().ToMutable(), "front"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AxebotsNormal;

impl EncounterBehavior for AxebotsNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
