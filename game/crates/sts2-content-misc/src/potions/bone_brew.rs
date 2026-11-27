// PORT-STATUS: done
//! `BoneBrew` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BoneBrew.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BoneBrew : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(15m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("6876bd"));
//         await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoneBrew;

impl Hooks<PotionRef> for BoneBrew {}

impl PotionBehavior for BoneBrew {
    fn on_use(&self, cx: &mut Cx, me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let amount = cx.potion_var(PotionId::BoneBrew, Var::Summon);
        OstyCmd::summon(cx, cx.owner(me), amount, Some(ModelRef::Potion(me)))?;
        Ok(())
    }
}
