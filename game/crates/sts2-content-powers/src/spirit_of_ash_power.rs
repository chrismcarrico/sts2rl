// PORT-STATUS: done
//! `SpiritOfAshPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpiritOfAshPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpiritOfAshPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Ethereal),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && cardPlay.Card.Keywords.Contains(CardKeyword.Ethereal))
//         {
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpiritOfAshPower;

hooks! { impl Hooks<PowerRef> for SpiritOfAshPower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner.Player && ...Ethereal`
        if Some(cx.card(play.card).owner) == cx.player_of(me.owner) && card::has_keyword(cx.g, play.card, Keywords::ETHEREAL) {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SpiritOfAshPower {}
