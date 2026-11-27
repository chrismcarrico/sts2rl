// PORT-STATUS: done
//! `Fiddle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Fiddle.cs`
//
// Hooks overridden in C#: ModifyHandDrawLate, ShouldDraw, AfterPreventingDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Fiddle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override decimal ModifyHandDrawLate(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         return count + (decimal)DynamicVars.Cards.IntValue;
//     }
//     public override bool ShouldDraw(Player player, bool fromHandDraw)
//     {
//         if (fromHandDraw)
//         {
//             return true;
//         }
//         if (player != Owner)
//         {
//             return true;
//         }
//         if (player.Creature.Side != player.Creature.CombatState.CurrentSide)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override Task AfterPreventingDraw()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fiddle;

// DROPPED(AfterPreventingDraw): Flash only.

hooks! { impl Hooks<RelicRef> for Fiddle {
    fn modify_hand_draw_late(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return count;`
        if player != g.owner(me) {
            return count;
        }
        count + Dec::from_i32(g.relic_var(RelicId::Fiddle, Var::Cards).trunc_i32())
    }
    fn should_draw(&self, g: &Game, me: RelicRef, player: PlayerId, from_hand_draw: bool) -> bool {
        if from_hand_draw {
            return true;
        }
        // MP: `if (player != Owner) return true;`
        if player != g.owner(me) {
            return true;
        }
        if g.creature(player.creature()).side != g.combat().side {
            return true;
        }
        false
    }
}}

impl RelicBehavior for Fiddle {}
