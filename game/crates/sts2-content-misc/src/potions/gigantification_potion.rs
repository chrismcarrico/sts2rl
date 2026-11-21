// PORT-STATUS: done
//! `GigantificationPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/GigantificationPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class GigantificationPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<GigantificationPower>(1m));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color(Colors.Red));
//         await PowerCmd.Apply<GigantificationPower>(choiceContext, target, DynamicVars["GigantificationPower"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GigantificationPotion;

impl Hooks<PotionRef> for GigantificationPotion {}

impl PotionBehavior for GigantificationPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::GigantificationPotion, Var::GigantificationPower);
        PowerCmd::apply(cx, PowerId::GigantificationPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
