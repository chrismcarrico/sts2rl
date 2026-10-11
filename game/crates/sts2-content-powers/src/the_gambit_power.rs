// PORT-STATUS: done
//! `TheGambitPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TheGambitPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TheGambitPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? _, CardModel? __)
//     {
//         if (target == Owner && props.IsPoweredAttack() && result.UnblockedDamage > 0)
//         {
//             await PowerCmd.Remove(this);
//             Flash();
//             await CreatureCmd.Kill(Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheGambitPower;

hooks! { impl Hooks<PowerRef> for TheGambitPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, props: ValueProp,
                             _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && props.is_powered_attack() && result.unblocked_damage > 0 {
            PowerCmd::remove(cx, me)?;
            CreatureCmd::kill(cx, me.owner, false)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for TheGambitPower {}
