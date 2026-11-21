// PORT-STATUS: done
//! `AutomationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AutomationPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType, DisplayAmount, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AutomationPower : PowerModel
// {
//     private class Data
//     {
//         public int cardsLeft = 10;
//     }
//     private const int _baseCardsLeft = 10;
//     private const string _baseCardsKey = "BaseCards";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => GetInternalData<Data>().cardsLeft;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("BaseCards", 10m));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner == Owner.Player)
//         {
//             Data data = GetInternalData<Data>();
//             data.cardsLeft--;
//             InvokeDisplayAmountChanged();
//             if (data.cardsLeft <= 0)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(Amount, Owner.Player);
//                 data.cardsLeft = 10;
//                 InvokeDisplayAmountChanged();
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `_baseCardsLeft`
const BASE_CARDS_LEFT: i32 = 10;
/// `Data.cardsLeft`, as a delta over its initial value 10.
pub const CARDS_LEFT_DELTA: usize = 0;

fn cards_left(g: &Game, me: PowerRef) -> i32 {
    BASE_CARDS_LEFT + g.power(me).data[CARDS_LEFT_DELTA]
}

pub struct AutomationPower;

hooks! { impl Hooks<PowerRef> for AutomationPower {
    fn after_card_drawn(&self, cx: &mut Cx, me: PowerRef, card: CardUid, _from_hand_draw: bool) -> R {
        // MP: `if (card.Owner == Owner.Player)`
        if Some(cx.card(card).owner) == cx.player_of(me.owner) {
            cx.power_mut(me).data[CARDS_LEFT_DELTA] -= 1;
            if cards_left(cx.g, me) <= 0 {
                let amount = Dec::from_i32(cx.power(me).amount);
                PlayerCmd::gain_energy(cx, cx.owner(card), amount)?;
                cx.power_mut(me).data[CARDS_LEFT_DELTA] = 0;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for AutomationPower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        cards_left(g, me)
    }
}
