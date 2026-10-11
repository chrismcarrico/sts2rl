// PORT-STATUS: stub
//! `StockPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StockPower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StockPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && target == Owner && Amount > 0)
//         {
//             await Cmd.CustomScaledWait(deathAnimLength, deathAnimLength);
//             Axebot axebot = (Axebot)ModelDb.Monster<Axebot>().ToMutable();
//             axebot.ShouldPlaySpawnAnimation = true;
//             axebot.StockAmount = Amount - 1;
//             await CreatureCmd.TriggerAnim(await CreatureCmd.Add(axebot, CombatState, Owner.Side, Owner.SlotName), "respawn", 0f);
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StockPower;

impl Hooks<PowerRef> for StockPower {}

impl PowerBehavior for StockPower {
    fn ported(&self) -> bool {
        false
    }
}
