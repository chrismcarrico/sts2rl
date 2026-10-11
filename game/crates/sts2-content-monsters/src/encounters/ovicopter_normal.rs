// PORT-STATUS: stub
//! `OvicopterNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/OvicopterNormal.cs`
//
// Other overrides: HasScene, Slots, RoomType, AllPossibleMonsters, GetCameraScaling, GetCameraOffset, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class OvicopterNormal : EncounterModel
// {
//     private const string _ovicopterSlot = "ovicopter";
//     private const string _eggSlotPrefix = "egg";
//     public override bool HasScene => true;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[6] { "egg1", "egg2", "egg3", "egg4", "egg5", "ovicopter" });
//     public override RoomType RoomType => RoomType.Monster;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<Ovicopter>(),
//         ModelDb.Monster<ToughEgg>()
//     });
//     public override float GetCameraScaling()
//     {
//         return 0.8f;
//     }
//     public override Vector2 GetCameraOffset()
//     {
//         return Vector2.Down * 50f + Vector2.Left * 100f;
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         List<(MonsterModel, string)> list = new List<(MonsterModel, string)>();
//         list.Add((ModelDb.Monster<Ovicopter>().ToMutable(), "ovicopter"));
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OvicopterNormal;

impl EncounterBehavior for OvicopterNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
