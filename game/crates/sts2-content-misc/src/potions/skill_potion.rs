// PORT-STATUS: done
//! `SkillPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/SkillPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class SkillPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Skill
//             select c, 3, Owner.RunState.Rng.CombatCardGeneration).ToList();
//         CardModel cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, cards, Owner, canSkip: true);
//         if (cardModel != null)
//         {
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SkillPotion;

impl Hooks<PotionRef> for SkillPotion {}

impl PotionBehavior for SkillPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().ty == CardType::Skill).collect();
        let cards = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 3, Stream::CombatCardGeneration);
        let card_model = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(_me), &cards, true)?;
        if let Some(card_model) = card_model {
            cx.card_mut(card_model).set_to_free_this_turn();
            CardPileCmd::add_generated_card_to_combat(cx, card_model, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
