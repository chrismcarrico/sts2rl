// PORT-STATUS: done
//! `StampedePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StampedePower.cs`
//
// Hooks overridden in C#: AfterAutoPostPlayPhaseEntered
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StampedePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterAutoPostPlayPhaseEntered(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         CardPile hand = PileType.Hand.GetPile(Owner.Player);
//         for (int i = 0; i < Amount; i++)
//         {
//             List<CardModel> items = hand.Cards.Where((CardModel c) => c.Type == CardType.Attack && !c.Keywords.Contains(CardKeyword.Unplayable)).ToList();
//             CardModel cardModel = Owner.Player.RunState.Rng.Shuffle.NextItem(items);
//             if (cardModel != null)
//             {
//                 await CardCmd.AutoPlay(choiceContext, cardModel, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StampedePower;

hooks! { impl Hooks<PowerRef> for StampedePower {
    fn after_auto_post_play_phase_entered(&self, cx: &mut Cx, me: PowerRef, _player: PlayerId) -> R {
        // player != Owner.Player
        if !cx.creature(me.owner).is_player {
            return Ok(());
        }
        let mut i = 0;
        while i < cx.power(me).amount {
            let items: Vec<CardUid> = cx
                .combat()
                .pcs[0].hand
                .iter()
                .copied()
                .filter(|c| cx.card(*c).ty() == CardType::Attack && !card::has_keyword(cx.g, *c, Keywords::UNPLAYABLE))
                .collect();
            let card_model = cx.rng(Stream::Shuffle).next_item(&items);
            if let Some(c) = card_model {
                CardCmd::auto_play(cx, c, None, AutoPlayType::Default, false)?;
            }
            i += 1;
        }
        Ok(())
    }
}}

impl PowerBehavior for StampedePower {}
