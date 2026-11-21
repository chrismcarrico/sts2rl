// PORT-STATUS: done
//! `SneakyPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SneakyPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SneakyPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner && cardPlay.Card.Type == CardType.Attack)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// Applied only by the multiplayer-only card `Sneaky`; ported literally (it reacts to *other* players' attacks).

pub struct SneakyPower;

hooks! { impl Hooks<PowerRef> for SneakyPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner.Creature != Owner && cardPlay.Card.Type == CardType.Attack)`
        if cx.owner_creature(play.card) != me.owner && cx.card(play.card).ty() == CardType::Attack {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for SneakyPower {}
