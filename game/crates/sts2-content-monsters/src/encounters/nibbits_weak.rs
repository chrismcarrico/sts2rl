// PORT-STATUS: done
//! `NibbitsWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/NibbitsWeak.cs`
//
// Other overrides: Tags, RoomType, IsWeak, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class NibbitsWeak : EncounterModel
// {
//     public override IEnumerable<EncounterTag> Tags => new _003C_003Ez__ReadOnlySingleElementList<EncounterTag>(EncounterTag.Nibbit);
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool IsWeak => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Nibbit>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         Nibbit nibbit = (Nibbit)ModelDb.Monster<Nibbit>().ToMutable();
//         nibbit.IsAlone = true;
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((nibbit, null));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::nibbit;

pub struct NibbitsWeak;

impl EncounterBehavior for NibbitsWeak {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::Nibbit).with(nibbit::IS_ALONE, 1)]
    }
}
