// PORT-STATUS: stub
//! `InfestedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InfestedPower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InfestedPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && Owner == target)
//         {
//             await Cmd.CustomScaledWait(deathAnimLength, deathAnimLength);
//             if (TestMode.IsOff)
//             {
//                 NRunMusicController.Instance.TriggerEliteSecondPhase();
//             }
//             for (int i = 0; i < 4; i++)
//             {
//                 Wriggler wriggler = (Wriggler)ModelDb.Monster<Wriggler>().ToMutable();
//                 wriggler.StartStunned = true;
//                 await CreatureCmd.Add(wriggler, CombatState, Owner.Side, PhrogParasiteElite.GetWrigglerSlotName(i));
//             }
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfestedPower;

impl Hooks<PowerRef> for InfestedPower {}

impl PowerBehavior for InfestedPower {
    fn ported(&self) -> bool {
        false
    }
}
