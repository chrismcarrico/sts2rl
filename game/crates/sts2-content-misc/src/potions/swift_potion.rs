// PORT-STATUS: done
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
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        // MP: `target.Player` (an AnyPlayer potion can be thrown to a teammate).
        let tp = cx.player_of(target).expect("AnyPlayer potion target is a player");
        CardPileCmd::draw(cx, tp, cx.potion_var(PotionId::SwiftPotion, Var::Cards), false)?;
        Ok(())
    }
}
