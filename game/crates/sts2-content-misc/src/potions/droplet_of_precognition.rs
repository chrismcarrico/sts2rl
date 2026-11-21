// PORT-STATUS: done
//! `DropletOfPrecognition` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/DropletOfPrecognition.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class DropletOfPrecognition : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner), Owner, new CardSelectorPrefs(SelectionScreenPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardPileCmd.Add(cardModel, PileType.Hand);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DropletOfPrecognition;

impl Hooks<PotionRef> for DropletOfPrecognition {}

impl PotionBehavior for DropletOfPrecognition {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let card_model = CardSelectCmd::from_combat_pile(cx, cx.owner(_me), PileType::Draw, Prefs::source(1), None)?.first().copied();
        if let Some(card_model) = card_model {
            CardPileCmd::add_to(cx, card_model, PileType::Hand)?;
        }
        Ok(())
    }
}
