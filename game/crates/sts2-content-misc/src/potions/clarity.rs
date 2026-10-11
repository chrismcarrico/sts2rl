// PORT-STATUS: stub
//! `Clarity` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/Clarity.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class Clarity : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<ClarityPower>(3m),
//         new CardsVar(1)
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("ac54b3"));
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, target.Player);
//         await PowerCmd.Apply<ClarityPower>(choiceContext, target, DynamicVars["ClarityPower"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Clarity;

impl Hooks<PotionRef> for Clarity {}

impl PotionBehavior for Clarity {
    fn ported(&self) -> bool {
        false
    }
}
