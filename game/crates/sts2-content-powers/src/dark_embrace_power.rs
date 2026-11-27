// PORT-STATUS: done
//! `DarkEmbracePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DarkEmbracePower.cs`
//
// Hooks overridden in C#: AfterCardExhausted, AfterSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DarkEmbracePower : PowerModel
// {
//     private class Data
//     {
//         public int etherealCount;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card.Owner.Creature == Owner)
//         {
//             if (causedByEthereal)
//             {
//                 GetInternalData<Data>().etherealCount++;
//             }
//             else
//             {
//                 await CardPileCmd.Draw(choiceContext, Amount, Owner.Player);
//             }
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Data data = GetInternalData<Data>();
//             await CardPileCmd.Draw(choiceContext, Amount * data.etherealCount, Owner.Player);
//             data.etherealCount = 0;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DarkEmbracePower;

/// `Data.etherealCount`
const ETHEREAL_COUNT: usize = 0;

hooks! { impl Hooks<PowerRef> for DarkEmbracePower {
    fn after_card_exhausted(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, caused_by_ethereal: bool) -> R {
        // MP: `if (card.Owner.Creature == Owner)`
        if cx.owner_creature(_card) == me.owner {
            if caused_by_ethereal {
                cx.power_mut(me).data[ETHEREAL_COUNT] += 1;
            } else {
                let amount = Dec::from_i32(cx.power(me).amount);
                CardPileCmd::draw(cx, cx.owner(me), amount, false)?;
            }
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let p = cx.power(me);
            let count = Dec::from_i32(p.amount * p.data[ETHEREAL_COUNT]);
            CardPileCmd::draw(cx, cx.owner(me), count, false)?;
            cx.power_mut(me).data[ETHEREAL_COUNT] = 0;
        }
        Ok(())
    }
}}

impl PowerBehavior for DarkEmbracePower {}
