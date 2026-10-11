// PORT-STATUS: done
//! `BattlewornDummyTimeLimitPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BattlewornDummyTimeLimitPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BattlewornDummyTimeLimitPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         if (Amount > 1)
//         {
//             await PowerCmd.Decrement(this);
//             return;
//         }
//         if (Owner.CombatState.Encounter is BattlewornDummyEventEncounter battlewornDummyEventEncounter)
//         {
//             battlewornDummyEventEncounter.RanOutOfTime = true;
//         }
//         await CreatureCmd.Escape(Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BattlewornDummyTimeLimitPower;

/// `BattlewornDummyEventEncounter.RanOutOfTime`: slot of `Combat::encounter_state`
/// (the encounter's file exports the same index as `RAN_OUT_OF_TIME`).
const RAN_OUT_OF_TIME: usize = 1;

hooks! { impl Hooks<PowerRef> for BattlewornDummyTimeLimitPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        if cx.power(me).amount > 1 {
            PowerCmd::decrement(cx, me)?;
            return Ok(());
        }
        if cx.combat().encounter == Some(EncounterId::BattlewornDummyEventEncounter) {
            cx.combat_mut().encounter_state[RAN_OUT_OF_TIME] = 1;
        }
        CreatureCmd::escape(cx, me.owner)?;
        Ok(())
    }
}}

impl PowerBehavior for BattlewornDummyTimeLimitPower {}
