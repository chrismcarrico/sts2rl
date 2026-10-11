// PORT-STATUS: stub
//! `SurprisePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SurprisePower.cs`
//
// Hooks overridden in C#: AfterDeath, ShouldStopCombatFromEnding
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SurprisePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented || Owner != target)
//         {
//             return;
//         }
//         await CreatureCmd.Add<SneakyGremlin>(CombatState, "sneaky");
//         Creature fatGremlin = await CreatureCmd.Add<FatGremlin>(CombatState, "fat");
//         int totalStolen = 0;
//         foreach (ThieveryPower powerInstance in Owner.GetPowerInstances<ThieveryPower>())
//         {
//             int intValue = powerInstance.DynamicVars.Gold.IntValue;
//             totalStolen += intValue;
//             HeistPower heistPower = (HeistPower)ModelDb.Power<HeistPower>().ToMutable();
//             heistPower.Target = powerInstance.Target;
//             await PowerCmd.Apply(choiceContext, heistPower, fatGremlin, intValue, Owner, null);
//         }
//         if (totalStolen > 0 && CombatState.Encounter is GremlinMercNormal gremlinMercNormal)
//         {
//             gremlinMercNormal.MarkGoldStolen();
//         }
//     }
//     public override bool ShouldStopCombatFromEnding()
//     {
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SurprisePower;

impl Hooks<PowerRef> for SurprisePower {}

impl PowerBehavior for SurprisePower {
    fn ported(&self) -> bool {
        false
    }
}
