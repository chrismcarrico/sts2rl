// PORT-STATUS: stub
//! `CoveredPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CoveredPower.cs`
//
// Hooks overridden in C#: AfterDeath, ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType, InstanceType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CoveredPower : PowerModel
// {
//     private const string _applierTag = "Applier";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Applier"));
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         ((StringVar)DynamicVars["Applier"]).StringValue = PlatformUtil.GetPlayerName(RunManager.Instance.NetService.Platform, Applier.Player.NetId);
//         InterceptPower interceptPower = Applier.GetPower<InterceptPower>();
//         if (interceptPower == null)
//         {
//             interceptPower = await PowerCmd.Apply<InterceptPower>(new ThrowingPlayerChoiceContext(), Applier, 1m, Owner, null);
//         }
//         interceptPower.AddCoveredCreature(Owner);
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
//         return 0m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CoveredPower;

impl Hooks<PowerRef> for CoveredPower {}

impl PowerBehavior for CoveredPower {
    fn ported(&self) -> bool {
        false
    }
}
