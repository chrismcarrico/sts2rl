// PORT-STATUS: done
//! `StarPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/StarPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class StarPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(3));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StarPotion;

impl Hooks<PotionRef> for StarPotion {}

impl PotionBehavior for StarPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        PlayerCmd::gain_stars(cx, cx.owner(_me), cx.potion_var(PotionId::StarPotion, Var::Stars))
    }
}
