// PORT-STATUS: done
//! `BigMushroom` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BigMushroom.cs`
//
// Hooks overridden in C#: AfterRoomEntered, ModifyHandDraw
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BigMushroom : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new MaxHpVar(20m),
//         new CardsVar(2)
//     });
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         Grow();
//     }
//     public override Task AfterRoomEntered(AbstractRoom _)
//     {
//         Grow();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyHandDraw(Player player, decimal cardsToDraw)
//     {
//         if (player != Owner)
//         {
//             return cardsToDraw;
//         }
//         if (Owner.PlayerCombatState.TurnNumber != 1)
//         {
//             return cardsToDraw;
//         }
//         return cardsToDraw - (decimal)DynamicVars.Cards.IntValue;
//     }
//     private void Grow()
//     {
//         NCombatRoom.Instance?.GetCreatureNode(Owner.Creature)?.ScaleTo(1.5f, 0.0);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BigMushroom;

// DROPPED(AfterRoomEntered): only calls Grow(), which scales the creature node.

hooks! { impl Hooks<RelicRef> for BigMushroom {
    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return cardsToDraw;`
        if player != g.owner(me) {
            return count;
        }
        if g.combat().turn_number != 1 {
            return count;
        }
        count - Dec::from_i32(g.relic_var(RelicId::BigMushroom, Var::Cards).trunc_i32())
    }
}}

impl RelicBehavior for BigMushroom {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let max_hp = cx.relic_var(RelicId::BigMushroom, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), max_hp)?;
        Ok(())
    }
}
