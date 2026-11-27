// PORT-STATUS: done
//! `ArtifactPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ArtifactPower.cs`
//
// Hooks overridden in C#: TryModifyPowerAmountReceived, AfterModifyingPowerAmountReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ArtifactPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     public override bool TryModifyPowerAmountReceived(PowerModel canonicalPower, Creature target, decimal amount, Creature? _, out decimal modifiedAmount)
//     {
//         if (target != Owner)
//         {
//             modifiedAmount = amount;
//             return false;
//         }
//         if (canonicalPower.GetTypeForAmount(amount) != PowerType.Debuff)
//         {
//             modifiedAmount = amount;
//             return false;
//         }
//         if (!canonicalPower.IsVisible)
//         {
//             modifiedAmount = amount;
//             return false;
//         }
//         modifiedAmount = 0m;
//         return true;
//     }
//     public override async Task AfterModifyingPowerAmountReceived(PowerModel power)
//     {
//         await PowerCmd.Decrement(this);
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return amount + (decimal)combatState.Players.Count - 1m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ArtifactPower;

hooks! { impl Hooks<PowerRef> for ArtifactPower {
    fn try_modify_power_amount_received(&self, _g: &Game, me: PowerRef, power: PowerId, target: CreatureId, amount: Dec, _applier: Option<CreatureId>) -> Option<Dec> {
        if target != me.owner {
            return None;
        }
        if PowerCmd::type_for_amount_of(power, power.def().ty, amount) != PowerType::Debuff {
            return None;
        }
        // `canonicalPower.IsVisible`: no power overrides `IsVisibleInternal` and a canonical power has no Target, so it is always true.
        Some(Dec::ZERO)
    }

    fn after_modifying_power_amount_received(&self, cx: &mut Cx, me: PowerRef, _power: PowerRef) -> R {
        PowerCmd::decrement(cx, me)
    }
}}

// MP: the `ShouldScaleInMultiplayer` and `GetScaledAmountForMultiplayer` overrides (listed in
// "Other overrides") are ported here.
// MP: the `Players.Count` of `GetScaledAmountForMultiplayer` is `g.players.len()`.
impl PowerBehavior for ArtifactPower {
    // MP: `ShouldScaleInMultiplayer => true`.
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
    // MP: `amount + Players.Count - 1`.
    fn scaled_amount_for_multiplayer(&self, g: &Game, _applier: Option<CreatureId>, amount: Dec, _target: CreatureId, _card_source: Option<CardUid>) -> Dec {
        let players = Dec::from_i32(g.players.len() as i32);
        amount + players - Dec::ONE
    }
}
