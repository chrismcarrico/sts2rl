// PORT-STATUS: done
//! `DanseMacabrePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DanseMacabrePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DanseMacabrePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.EnergyCost.GetResolved() >= DynamicVars.Energy.IntValue)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DanseMacabrePower;

hooks! { impl Hooks<PowerRef> for DanseMacabrePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && ...`
        if cx.owner_creature(play.card) == me.owner && card::cost_resolved(cx.g, play.card) >= cx.power_var(PowerId::DanseMacabrePower, Var::Energy).trunc_i32() {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for DanseMacabrePower {}
