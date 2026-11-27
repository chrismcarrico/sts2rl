// PORT-STATUS: done
//! `LiquidMemories` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/LiquidMemories.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class LiquidMemories : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color(Colors.Blue));
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Discard.GetPile(Owner), Owner, new CardSelectorPrefs(SelectionScreenPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.Add(cardModel, PileType.Hand);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LiquidMemories;

impl Hooks<PotionRef> for LiquidMemories {}

impl PotionBehavior for LiquidMemories {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let card_model = CardSelectCmd::from_combat_pile(cx, cx.owner(_me), PileType::Discard, Prefs::source(1), None)?.first().copied();
        if let Some(card_model) = card_model {
            cx.card_mut(card_model).set_to_free_this_turn();
            CardPileCmd::add_to(cx, card_model, PileType::Hand)?;
        }
        Ok(())
    }
}
