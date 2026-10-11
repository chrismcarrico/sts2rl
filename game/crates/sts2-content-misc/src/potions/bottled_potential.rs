// PORT-STATUS: stub
//! `BottledPotential` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BottledPotential.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BottledPotential : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(5));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("e645db"));
//         await CardPileCmd.Add(PileType.Hand.GetPile(target.Player).Cards, PileType.Draw);
//         await CardPileCmd.Shuffle(choiceContext, target.Player);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, target.Player);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BottledPotential;

impl Hooks<PotionRef> for BottledPotential {}

impl PotionBehavior for BottledPotential {
    fn ported(&self) -> bool {
        false
    }
}
