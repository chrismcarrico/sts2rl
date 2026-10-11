// PORT-STATUS: done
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

/// `_goldWasStolen` (set through `MarkGoldStolen()` by `SurprisePower`).
pub const GOLD_WAS_STOLEN: usize = 0;

impl EncounterBehavior for GremlinMercNormal {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::GremlinMerc, "merc")]
    }

    fn gold_proportion(&self, g: &Game) -> f32 {
        let c = g.combat();
        if !c.escaped.iter().any(|e| g.creature(*e).monster_id() == Some(MonsterId::FatGremlin)) {
            return 1f32;
        }
        if c.encounter_state[GOLD_WAS_STOLEN] == 0 {
            return 0.5f32;
        }
        0f32
    }
}
