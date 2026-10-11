// PORT-STATUS: done
//! `TrackingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TrackingPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TrackingPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (dealer != Owner && !Owner.Pets.Contains(dealer))
//         {
//             return 1m;
//         }
//         if (target == null || !target.HasPower<WeakPower>())
//         {
//             return 1m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TrackingPower;

hooks! { impl Hooks<PowerRef> for TrackingPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        if card_source.is_none() {
            return Dec::ONE;
        }
        if !crate::helpers_silent::is_owner_or_pet(g, me.owner, dealer) {
            return Dec::ONE;
        }
        match target {
            Some(t) if g.has_power(t, PowerId::WeakPower) => Dec::from_i32(g.power(me).amount),
            _ => Dec::ONE,
        }
    }

}}

impl PowerBehavior for TrackingPower {}
