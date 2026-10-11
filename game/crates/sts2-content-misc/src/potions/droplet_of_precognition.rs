// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
}
