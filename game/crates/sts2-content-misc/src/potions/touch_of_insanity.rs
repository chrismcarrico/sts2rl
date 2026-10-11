// PORT-STATUS: stub
//! `TouchOfInsanity` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/TouchOfInsanity.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class TouchOfInsanity : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: (CardModel c) => c.CostsEnergyOrStars(includeGlobalModifiers: false) || c.CostsEnergyOrStars(includeGlobalModifiers: true), source: this)).FirstOrDefault()?.SetToFreeThisCombat();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TouchOfInsanity;

impl Hooks<PotionRef> for TouchOfInsanity {}

impl PotionBehavior for TouchOfInsanity {
    fn ported(&self) -> bool {
        false
    }
}
