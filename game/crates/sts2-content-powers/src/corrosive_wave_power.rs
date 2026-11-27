// PORT-STATUS: done
//! `CorrosiveWavePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CorrosiveWavePower.cs`
//
// Hooks overridden in C#: AfterCardDrawn, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CorrosiveWavePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return;
//         }
//         Flash();
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(hittableEnemy);
//             if (nCreature != null)
//             {
//                 NGaseousImpactVfx child = NGaseousImpactVfx.Create(nCreature.VfxSpawnPosition, new Color("83eb85"));
//                 NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child);
//             }
//         }
//         await PowerCmd.Apply<PoisonPower>(choiceContext, CombatState.HittableEnemies, Amount, Owner, null);
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CorrosiveWavePower;

hooks! { impl Hooks<PowerRef> for CorrosiveWavePower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, _from_hand_draw: bool) -> R {
        // MP: `if (card.Owner.Creature != Owner)`
        if cx.owner_creature(_card) != me.owner {
            return Ok(());
        }
        let enemies = cx.hittable_enemies();
        let amount = Dec::from_i32(cx.power(me).amount);
        PowerCmd::apply_all(cx, PowerId::PoisonPower, &enemies, amount, Some(me.owner), None)?;
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for CorrosiveWavePower {}
