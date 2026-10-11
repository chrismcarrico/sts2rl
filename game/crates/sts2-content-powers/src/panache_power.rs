// PORT-STATUS: stub
//! `PanachePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PanachePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, DisplayAmount, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PanachePower : PowerModel
// {
//     private class Data
//     {
//         public bool alreadyApplied;
//     }
//     private const int _baseCardsLeft = 5;
//     private const string _cardsLeftKey = "CardsLeft";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => DynamicVars["CardsLeft"].IntValue;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CardsLeft", 5m));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return;
//         }
//         Data data = GetInternalData<Data>();
//         if (data.alreadyApplied)
//         {
//             DynamicVars["CardsLeft"].BaseValue--;
//             InvokeDisplayAmountChanged();
//             if (DynamicVars["CardsLeft"].IntValue <= 0)
//             {
//                 await Cmd.Wait(0.5f);
//                 await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner);
//                 DynamicVars["CardsLeft"].BaseValue = 5m;
//                 InvokeDisplayAmountChanged();
//             }
//         }
//         data.alreadyApplied = true;
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         DynamicVars["CardsLeft"].BaseValue = 5m;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PanachePower;

impl Hooks<PowerRef> for PanachePower {}

impl PowerBehavior for PanachePower {
    fn ported(&self) -> bool {
        false
    }
}
