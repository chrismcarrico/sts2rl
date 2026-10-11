// PORT-STATUS: stub
//! `GamblersBrew` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/GamblersBrew.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class GamblersBrew : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("a19f91"));
//         List<CardModel> list = (await CardSelectCmd.FromHandForDiscard(choiceContext, Owner, new CardSelectorPrefs(SelectionScreenPrompt, 0, 999999999), null, this)).ToList();
//         await CardCmd.DiscardAndDraw(choiceContext, list, list.Count);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GamblersBrew;

impl Hooks<PotionRef> for GamblersBrew {}

impl PotionBehavior for GamblersBrew {
    fn ported(&self) -> bool {
        false
    }
}
