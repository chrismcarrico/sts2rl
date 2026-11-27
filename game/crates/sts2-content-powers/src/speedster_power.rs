// PORT-STATUS: done
//! `SpeedsterPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpeedsterPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpeedsterPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (!fromHandDraw && card.Owner.Creature == Owner && card.Owner.Creature.CombatState.CurrentSide == card.Owner.Creature.Side)
//         {
//             VfxCmd.PlayOnCreatureCenters(CombatState.HittableEnemies, "vfx/vfx_attack_slash");
//             SfxCmd.Play("slash_attack.mp3");
//             await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpeedsterPower;

hooks! { impl Hooks<PowerRef> for SpeedsterPower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, from_hand_draw: bool) -> R {
        // MP: `!fromHandDraw && card.Owner.Creature == Owner && CurrentSide == card.Owner.Creature.Side`
        let p = cx.owner_creature(_card);
        if !from_hand_draw && p == me.owner && cx.combat().side == cx.creature(p).side {
            let enemies = cx.hittable_enemies();
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage(cx, &enemies, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for SpeedsterPower {}
