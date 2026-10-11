// PORT-STATUS: done
//! `DenseVegetationEventEncounter` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/DenseVegetationEventEncounter.cs`
//
// Other overrides: RoomType, Slots, HasScene, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class DenseVegetationEventEncounter : EncounterModel
// {
//     private const string _wrigglerSlotPrefix = "wriggler";
//     public override RoomType RoomType => RoomType.Monster;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[4] { "wriggler1", "wriggler2", "wriggler3", "wriggler4" });
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Wriggler>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         List<(MonsterModel, string)> list = new List<(MonsterModel, string)>();
//         foreach (string slot in Slots)
//         {
//             Wriggler wriggler = (Wriggler)ModelDb.Monster<Wriggler>().ToMutable();
//             wriggler.StartStunned = false;
//             list.Add((wriggler, slot));
//         }
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::wriggler;

pub struct DenseVegetationEventEncounter;

impl EncounterBehavior for DenseVegetationEventEncounter {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        // foreach (string slot in Slots) { wriggler.StartStunned = false; }
        EncounterId::DenseVegetationEventEncounter.def().slots.iter().map(|slot| Spawn::at(MonsterId::Wriggler, slot).with(wriggler::START_STUNNED, 0)).collect()
    }
}
