// PORT-STATUS: done
//! `FruitJuice` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/FruitJuice.cs`
//
// Other overrides: Rarity, Usage, TargetType, CanBeGeneratedInCombat, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class FruitJuice : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.AnyTime;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(5m));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await CreatureCmd.GainMaxHp(target, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FruitJuice;

impl Hooks<PotionRef> for FruitJuice {}

impl PotionBehavior for FruitJuice {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        CreatureCmd::gain_max_hp(cx, target, cx.potion_var(PotionId::FruitJuice, Var::MaxHp))
    }
}
