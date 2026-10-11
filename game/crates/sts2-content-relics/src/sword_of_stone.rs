// PORT-STATUS: done
//! `SwordOfStone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SwordOfStone.cs`
//
// Hooks overridden in C#: AfterCombatVictory
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SwordOfStone : RelicModel
// {
//     private const string _elitesKey = "Elites";
//     private int _elitesDefeated;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount => ElitesDefeated;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Elites", 5m));
//     [SavedProperty]
//     public int ElitesDefeated
//     {
//         get
//         {
//             return _elitesDefeated;
//         }
//         set
//         {
//             AssertMutable();
//             _elitesDefeated = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterCombatVictory(CombatRoom room)
//     {
//         if (room.RoomType == RoomType.Elite)
//         {
//             ElitesDefeated++;
//             Flash();
//             if ((decimal)ElitesDefeated >= DynamicVars["Elites"].BaseValue)
//             {
//                 await RelicCmd.Replace(this, ModelDb.Relic<SwordOfJade>().ToMutable());
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwordOfStone;

/// `ElitesDefeated` (`[SavedProperty]`)
const ELITES_DEFEATED: usize = 0;

hooks! { impl Hooks<RelicRef> for SwordOfStone {
    fn after_combat_victory(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if room.room_type == RoomType::Elite {
            cx.relic_mut(me).unwrap().state[ELITES_DEFEATED] += 1;
            if Dec::from_i32(cx.relic(me).unwrap().state[ELITES_DEFEATED]) >= cx.relic_var(RelicId::SwordOfStone, Var::Elites) {
                RelicCmd::replace(cx, me, RelicId::SwordOfJade)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for SwordOfStone {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[ELITES_DEFEATED])
    }
}
