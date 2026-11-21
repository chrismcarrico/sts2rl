// PORT-STATUS: done
//! `DevourLifePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DevourLifePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DevourLifePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromCard<Soul>(),
//         HoverTipFactory.Static(StaticHoverTip.SummonStatic)
//     });
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card is Soul && cardPlay.Card.Owner.Creature == Owner)
//         {
//             await OstyCmd.Summon(choiceContext, cardPlay.Card.Owner, Amount, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DevourLifePower;

hooks! { impl Hooks<PowerRef> for DevourLifePower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card is Soul && cardPlay.Card.Owner.Creature == Owner`
        if cx.card(play.card).id == CardId::Soul && cx.owner_creature(play.card) == me.owner {
            let amount = Dec::from_i32(cx.power(me).amount);
            // `OstyCmd.Summon(.., cardPlay.Card.Owner, ..)`
            OstyCmd::summon(cx, cx.owner(play.card), amount, Some(ModelRef::Power(me)))?;
        }
        Ok(())
    }
}}

impl PowerBehavior for DevourLifePower {}
