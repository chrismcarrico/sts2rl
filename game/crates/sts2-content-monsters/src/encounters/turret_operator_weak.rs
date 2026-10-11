// PORT-STATUS: done
//! `TurretOperatorWeak` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/TurretOperatorWeak.cs`
//
// Other overrides: RoomType, IsWeak, AllPossibleMonsters, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class TurretOperatorWeak : EncounterModel
// {
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool IsWeak => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<LivingShield>(),
//         ModelDb.Monster<TurretOperator>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlyArray<(MonsterModel, string)>(new (MonsterModel, string)[2]
//         {
//             (ModelDb.Monster<LivingShield>().ToMutable(), null),
//             (ModelDb.Monster<TurretOperator>().ToMutable(), null)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TurretOperatorWeak;

impl EncounterBehavior for TurretOperatorWeak {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::new(MonsterId::LivingShield), Spawn::new(MonsterId::TurretOperator)]
    }
}
