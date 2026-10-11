// PORT-STATUS: stub
//! `TheObscuraNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TheObscuraNormal.cs`
//
// Other overrides: RoomType, Slots, HasScene, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TheObscuraNormal : EncounterModel
// {
//     public const string illusionSlot = "illusion";
//     private const string _obscuraSlot = "obscura";
//     public override RoomType RoomType => RoomType.Monster;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[2] { "illusion", "obscura" });
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<TheObscura>(),
//         ModelDb.Monster<Parafright>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<TheObscura>().ToMutable(), "obscura"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheObscuraNormal;

impl EncounterBehavior for TheObscuraNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
