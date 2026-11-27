// PORT-STATUS: done
//! `BeetleJuice` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BeetleJuice.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BeetleJuice : PotionModel
// {
//     private const string _damageDecreaseKey = "DamageDecrease";
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyEnemy;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("DamageDecrease", 30m),
//         new RepeatVar(4)
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("65cf81"));
//         await PowerCmd.Apply<ShrinkPower>(choiceContext, target, DynamicVars.Repeat.BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeetleJuice;

impl Hooks<PotionRef> for BeetleJuice {}

impl PotionBehavior for BeetleJuice {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::BeetleJuice, Var::Repeat);
        PowerCmd::apply(cx, PowerId::ShrinkPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
