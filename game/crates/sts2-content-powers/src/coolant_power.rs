// PORT-STATUS: done
//! `CoolantPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CoolantPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CoolantPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             int num = (from orb in Owner.Player.PlayerCombatState.OrbQueue.Orbs
//                 group orb by orb.Id).Count();
//             await CreatureCmd.GainBlock(Owner, num * Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CoolantPower;

hooks! { impl Hooks<PowerRef> for CoolantPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            // `Orbs.GroupBy(orb => orb.Id).Count()`
            let mut kinds: Vec<OrbId> = Vec::new();
            for o in &cx.pc(cx.owner(me)).orbs {
                if !kinds.contains(&o.id) {
                    kinds.push(o.id);
                }
            }
            let num = kinds.len() as i32;
            let amount = Dec::from_i32(num * cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for CoolantPower {}
