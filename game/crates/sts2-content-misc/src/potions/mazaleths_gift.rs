// PORT-STATUS: done
//! `MazalethsGift` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/MazalethsGift.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class MazalethsGift : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<RitualPower>(1m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<RitualPower>(),
//         HoverTipFactory.FromPower<StrengthPower>()
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await PowerCmd.Apply<RitualPower>(choiceContext, target, DynamicVars["RitualPower"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MazalethsGift;

impl Hooks<PotionRef> for MazalethsGift {}

impl PotionBehavior for MazalethsGift {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::MazalethsGift, Var::RitualPower);
        PowerCmd::apply(cx, PowerId::RitualPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
