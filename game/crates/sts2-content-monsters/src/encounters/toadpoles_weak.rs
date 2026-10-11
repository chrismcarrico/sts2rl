// PORT-STATUS: done
//! `ToadpolesWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/ToadpolesWeak.cs`
//
// Other overrides: RoomType, IsWeak, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class ToadpolesWeak : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool IsWeak => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<Toadpole>());
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         Toadpole toadpole = (Toadpole)ModelDb.Monster<Toadpole>().ToMutable();
//         toadpole.IsFront = true;
//         Toadpole toadpole2 = (Toadpole)ModelDb.Monster<Toadpole>().ToMutable();
//         toadpole2.IsFront = false;
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (toadpole, null),
//             (toadpole2, null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::monsters::toadpole;

pub struct ToadpolesWeak;

impl EncounterBehavior for ToadpolesWeak {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::Toadpole).with(toadpole::IS_FRONT, 1), Spawn::new(MonsterId::Toadpole).with(toadpole::IS_FRONT, 0)]
    }
}
