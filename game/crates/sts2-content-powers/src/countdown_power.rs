// PORT-STATUS: done
//! `CountdownPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CountdownPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CountdownPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             Creature creature = Owner.Player.RunState.Rng.CombatTargets.NextItem(CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 await PowerCmd.Apply<DoomPower>(new ThrowingPlayerChoiceContext(), creature, Amount, Owner, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CountdownPower;

hooks! { impl Hooks<PowerRef> for CountdownPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let enemies = cx.hittable_enemies();
            let creature = cx.rng(Stream::CombatTargets).next_item(&enemies);
            if let Some(creature) = creature {
                let amount = Dec::from_i32(cx.power(me).amount);
                PowerCmd::apply(cx, PowerId::DoomPower, creature, amount, Some(me.owner), None)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for CountdownPower {}
