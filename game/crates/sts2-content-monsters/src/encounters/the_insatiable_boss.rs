// PORT-STATUS: stub
//! `TheInsatiableBoss` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TheInsatiableBoss.cs`
//
// Other overrides: CustomBgm, RoomType, HasCustomBackground, AmbientSfx, AllPossibleMonsters, GetCameraScaling, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TheInsatiableBoss : EncounterModel
// {
//     public override string CustomBgm => "event:/music/act2_boss_the_insatiable";
//     public override RoomType RoomType => RoomType.Boss;
//     protected override bool HasCustomBackground => true;
//     public override string AmbientSfx => "event:/sfx/ambience/act2_ambience_the_insatiable";
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<TheInsatiable>());
//     public override float GetCameraScaling()
//     {
//         return 0.9f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<TheInsatiable>().ToMutable(), null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheInsatiableBoss;

impl EncounterBehavior for TheInsatiableBoss {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
