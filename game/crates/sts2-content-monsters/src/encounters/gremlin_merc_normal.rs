// PORT-STATUS: stub
//! `GremlinMercNormal` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/GremlinMercNormal.cs`
//
// Other overrides: RoomType, HasScene, AllPossibleMonsters, GenerateMonsters, CalculateGoldProportion
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class GremlinMercNormal : EncounterModel
// {
//     public const string mercSlot = "merc";
//     public const string sneakySlot = "sneaky";
//     public const string fatSlot = "fat";
//     private bool _goldWasStolen;
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[3]
//     {
//         ModelDb.Monster<GremlinMerc>(),
//         ModelDb.Monster<FatGremlin>(),
//         ModelDb.Monster<SneakyGremlin>()
//     });
//     private bool GoldWasStolen
//     {
//         get
//         {
//             return _goldWasStolen;
//         }
//         set
//         {
//             AssertMutable();
//             _goldWasStolen = value;
//         }
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<GremlinMerc>().ToMutable(), "merc"));
//     }
//     public void MarkGoldStolen()
//     {
//         GoldWasStolen = true;
//     }
//     public override float CalculateGoldProportion(CombatState combatState)
//     {
//         if (!combatState.EscapedCreatures.Any((Creature c) => c.Monster is FatGremlin))
//         {
//             return 1f;
//         }
//         if (!GoldWasStolen)
//         {
//             return 0.5f;
//         }
//         return 0f;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GremlinMercNormal;

impl EncounterBehavior for GremlinMercNormal {
    fn ported(&self) -> bool {
        false
    }
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        Vec::new()
    }
}
