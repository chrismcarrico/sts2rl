// PORT-STATUS: done
//! `Toolbox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Toolbox.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Toolbox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration).ToList();
//             CardModel cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, cards, Owner);
//             if (cardModel != null)
//             {
//                 await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Toolbox;

hooks! { impl Hooks<RelicRef> for Toolbox {
    fn before_hand_draw(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && TurnNumber == 1)`
        if player == cx.owner(_me) && cx.combat().turn_number == 1 {
            // MP-APPROX: `GetUnlockedCards(.., RunState.CardMultiplayerConstraint)`: the engine's pool
            // always drops MultiplayerOnly cards (core request mp-relics-a #1).
            let pool = CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool);
            let count = cx.relic_var(RelicId::Toolbox, Var::Cards).trunc_i32() as usize;
            let cards = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, count, Stream::CombatCardGeneration);
            let card_model = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(_me), &cards, false)?;
            if let Some(c) = card_model {
                CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for Toolbox {}
