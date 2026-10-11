// PORT-STATUS: stub
//! `GuardedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GuardedPower.cs`
//
// Hooks overridden in C#: AfterDeath, ModifyDamageMultiplicative
// Other overrides: Type, StackType, InstanceType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GuardedPower : PowerModel
// {
//     private const string _applierTag = "Applier";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Applier"));
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         ((StringVar)DynamicVars["Applier"]).StringValue = PlatformUtil.GetPlayerName(RunManager.Instance.NetService.Platform, Applier.Player.NetId);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return 0.5m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GuardedPower;

impl Hooks<PowerRef> for GuardedPower {}

impl PowerBehavior for GuardedPower {
    fn ported(&self) -> bool {
        false
    }
}
