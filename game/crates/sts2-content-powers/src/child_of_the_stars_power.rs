// PORT-STATUS: done
//! `ChildOfTheStarsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ChildOfTheStarsPower.cs`
//
// Hooks overridden in C#: AfterStarsSpent
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ChildOfTheStarsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterStarsSpent(int amount, Player spender)
//     {
//         if (amount > 0 && spender == Owner.Player)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount * amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChildOfTheStarsPower;

hooks! { impl Hooks<PowerRef> for ChildOfTheStarsPower {
    fn after_stars_spent(&self, cx: &mut Cx, me: PowerRef, spender: PlayerId, amount: i32) -> R {
        // MP: `spender == Owner.Player`
        if amount > 0 && cx.player_of(me.owner) == Some(spender) {
            let block = Dec::from_i32(cx.power(me).amount * amount);
            CreatureCmd::gain_block(cx, me.owner, block, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ChildOfTheStarsPower {}
