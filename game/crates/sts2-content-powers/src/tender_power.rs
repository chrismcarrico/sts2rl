// PORT-STATUS: done
//! `TenderPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TenderPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TenderPower : PowerModel
// {
//     private int _cardsPlayedThisTurn;
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => CardsPlayedThisTurn;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     private int CardsPlayedThisTurn
//     {
//         get
//         {
//             return _cardsPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsPlayedThisTurn = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player)
//         {
//             CardsPlayedThisTurn++;
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, -1m, Applier, null, silent: true);
//             await PowerCmd.Apply<DexterityPower>(choiceContext, Owner, -1m, Applier, null, silent: true);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, CardsPlayedThisTurn, Applier, null, silent: true);
//             await PowerCmd.Apply<DexterityPower>(choiceContext, Owner, CardsPlayedThisTurn, Applier, null, silent: true);
//             CardsPlayedThisTurn = 0;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TenderPower;

/// `_cardsPlayedThisTurn`
pub const CARDS_PLAYED_THIS_TURN: usize = 0;

hooks! { impl Hooks<PowerRef> for TenderPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner.Player)`
        if cx.player_of(me.owner) == Some(cx.card(play.card).owner) {
            cx.power_mut(me).data[CARDS_PLAYED_THIS_TURN] += 1;
            let applier = cx.power(me).applier;
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, dec!(-1), applier, None)?;
            PowerCmd::apply(cx, PowerId::DexterityPower, me.owner, dec!(-1), applier, None)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let applier = cx.power(me).applier;
            let played = cx.power(me).data[CARDS_PLAYED_THIS_TURN];
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, Dec::from_i32(played), applier, None)?;
            let played = cx.power(me).data[CARDS_PLAYED_THIS_TURN];
            PowerCmd::apply(cx, PowerId::DexterityPower, me.owner, Dec::from_i32(played), applier, None)?;
            cx.power_mut(me).data[CARDS_PLAYED_THIS_TURN] = 0;
        }
        Ok(())
    }
}}

impl PowerBehavior for TenderPower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        g.power(me).data[CARDS_PLAYED_THIS_TURN]
    }
}
