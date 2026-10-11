// PORT-STATUS: done
//! `HangPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HangPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HangPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Hang>());
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!(cardSource is Hang))
//         {
//             return 1m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HangPower;

hooks! { impl Hooks<PowerRef> for HangPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        // !(cardSource is Hang)
        if !card_source.is_some_and(|c| g.card(c).id == CardId::Hang) {
            return Dec::ONE;
        }
        Dec::from_i32(g.power(me).amount)
    }
}}

impl PowerBehavior for HangPower {}
