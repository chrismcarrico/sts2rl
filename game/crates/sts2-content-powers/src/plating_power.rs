// PORT-STATUS: stub
//! `PlatingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PlatingPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart, BeforeSideTurnEndEarly, AfterSideTurnStart
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, AfterApplied, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PlatingPower : PowerModel
// {
//     private const string _decrementKey = "Decrement";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Decrement", 1m));
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (Owner.Side == CombatSide.Enemy)
//         {
//             DynamicVars["Decrement"].BaseValue = Owner.CombatState.RunState.Players.Count;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (side != CombatSide.Player)
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.IsPlayer)
//         {
//             return Task.CompletedTask;
//         }
//         if (combatState.RoundNumber > 1)
//         {
//             return Task.CompletedTask;
//         }
//         return CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//     }
//     public override async Task BeforeSideTurnEndEarly(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner) && (Owner.Player == null || Owner.Player.PlayerCombatState.TurnNumber != 1) && (Owner.Side != CombatSide.Enemy || combatState.RoundNumber != 1))
//         {
//             if (Owner.Side == CombatSide.Enemy)
//             {
//                 await PowerCmd.ModifyAmount(new ThrowingPlayerChoiceContext(), this, -DynamicVars["Decrement"].BaseValue, null, null);
//             }
//             else
//             {
//                 await PowerCmd.Decrement(this);
//             }
//         }
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return (decimal)((combatState.Players.Count - 1) * 2 + 1) * amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PlatingPower;

impl Hooks<PowerRef> for PlatingPower {}

impl PowerBehavior for PlatingPower {
    fn ported(&self) -> bool {
        false
    }
}
