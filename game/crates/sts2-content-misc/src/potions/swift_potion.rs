// PORT-STATUS: stub
//! `SwiftPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/SwiftPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class SwiftPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("45e6d0"));
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, target.Player);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwiftPotion;

impl Hooks<PotionRef> for SwiftPotion {}

impl PotionBehavior for SwiftPotion {
    fn ported(&self) -> bool {
        false
    }
}
