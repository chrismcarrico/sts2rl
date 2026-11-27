// PORT-STATUS: done
//! `SignalBoostPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SignalBoostPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayCount, AfterModifyingCardPlayCount
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SignalBoostPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return playCount;
//         }
//         if (card.Type != CardType.Power)
//         {
//             return playCount;
//         }
//         return playCount + 1;
//     }
//     public override async Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         await PowerCmd.Decrement(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SignalBoostPower;

hooks! { impl Hooks<PowerRef> for SignalBoostPower {
    fn modify_card_play_count(&self, g: &Game, me: PowerRef, card: CardUid, _target: Option<CreatureId>, play_count: i32) -> i32 {
        // MP: `if (card.Owner.Creature != Owner)`
        if g.owner_creature(card) != me.owner {
            return play_count;
        }
        if g.card(card).ty() != CardType::Power {
            return play_count;
        }
        play_count + 1
    }

    fn after_modifying_card_play_count(&self, cx: &mut Cx, me: PowerRef, _card: CardUid) -> R {
        PowerCmd::decrement(cx, me)?;
        Ok(())
    }
}}

impl PowerBehavior for SignalBoostPower {}
