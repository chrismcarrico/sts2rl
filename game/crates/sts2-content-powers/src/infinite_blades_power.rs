// PORT-STATUS: done
//! `InfiniteBladesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InfiniteBladesPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InfiniteBladesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>());
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             Flash();
//             await Shiv.CreateInHand(Owner.Player, Amount, combatState);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfiniteBladesPower;

hooks! { impl Hooks<PowerRef> for InfiniteBladesPower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            let amount = cx.power(me).amount;
            shared::shiv::create_in_hand(cx, player, amount)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for InfiniteBladesPower {}
