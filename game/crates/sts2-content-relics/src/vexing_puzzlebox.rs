// PORT-STATUS: done
//! `VexingPuzzlebox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VexingPuzzlebox.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VexingPuzzlebox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             CardModel cardModel = CardFactory.GetDistinctForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 1, Owner.RunState.Rng.CombatCardGeneration).First();
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VexingPuzzlebox;

hooks! { impl Hooks<RelicRef> for VexingPuzzlebox {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && TurnNumber == 1)`
        if player == cx.owner(_me) && cx.combat().turn_number == 1 {
            let pool = CardFactory::character_cards(cx.g, cx.owner(_me));
            let card_model = *CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 1, Stream::CombatCardGeneration).first().expect("First()");
            cx.card_mut(card_model).set_to_free_this_turn();
            CardPileCmd::add_generated_card_to_combat(cx, card_model, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for VexingPuzzlebox {}
