// PORT-STATUS: done
//! `ShriekPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShriekPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType, AllowNegative, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShriekPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool AllowNegative => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Stun));
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && result.UnblockedDamage > 0 && target.CurrentHp <= Amount)
//         {
//             Flash();
//             await CreatureCmd.Stun(Owner, ((TerrorEel)Owner.Monster).TerrorState.StateId);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShriekPower;

hooks! { impl Hooks<PowerRef> for ShriekPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && result.unblocked_damage > 0 && cx.creature(target).hp <= cx.power(me).amount {
            // `((TerrorEel)Owner.Monster).TerrorState.StateId`
            CreatureCmd::stun(cx, me.owner, Some("TERROR_MOVE"))?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` override (listed in "Other overrides") is ported here.
impl PowerBehavior for ShriekPower {
    // MP: `ShouldScaleInMultiplayer => true` (the amount an enemy receives is scaled by the base
    // `GetScaledAmountForMultiplayer`).
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
}
