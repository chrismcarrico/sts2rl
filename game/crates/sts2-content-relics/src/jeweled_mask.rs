// PORT-STATUS: done
//! `JeweledMask` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/JeweledMask.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class JeweledMask : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             IReadOnlyList<CardModel> cards = PileType.Draw.GetPile(player).Cards;
//             List<CardModel> list = cards.Where((CardModel c) => c.Type == CardType.Power).ToList();
//             if (list.Count != 0)
//             {
//                 CardModel cardModel = player.RunState.Rng.CombatCardSelection.NextItem(list);
//                 Flash();
//                 cardModel.SetToFreeThisTurn();
//                 await CardPileCmd.Add(cardModel, PileType.Hand);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JeweledMask;

hooks! { impl Hooks<RelicRef> for JeweledMask {
    fn before_hand_draw(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)`; `PileType.Draw.GetPile(player)`
        if player == cx.owner(_me) && cx.combat().turn_number <= 1 {
            let list: Vec<CardUid> = cx.pc(player).draw.iter().copied().filter(|c| cx.card(*c).ty() == CardType::Power).collect();
            if !list.is_empty() {
                let card = cx.rng(Stream::CombatCardSelection).next_item(&list).expect("non-empty");
                cx.card_mut(card).set_to_free_this_turn();
                CardPileCmd::add_to(cx, card, PileType::Hand)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for JeweledMask {}
