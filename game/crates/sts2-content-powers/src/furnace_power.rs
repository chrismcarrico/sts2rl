// PORT-STATUS: done
//! `FurnacePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/FurnacePower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class FurnacePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             await ForgeCmd.Forge(Amount, Owner.Player, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FurnacePower;

hooks! { impl Hooks<PowerRef> for FurnacePower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            // `ForgeCmd.Forge(Amount, Owner.Player, this)`
            let Some(player) = cx.player_of(me.owner) else { return Ok(()) };
            ForgeCmd::forge(cx, player, amount, Some(ModelRef::Power(me)))?;
        }
        Ok(())
    }
}}

impl PowerBehavior for FurnacePower {}
