// PORT-STATUS: stub
//! `TangledPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TangledPower.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterSideTurnEnd, TryModifyEnergyCostInCombat
// Other overrides: Type, StackType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TangledPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         IEnumerable<CardModel> enumerable = Owner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Attack);
//         foreach (CardModel item in enumerable)
//         {
//             await CardCmd.Afflict<Entangled>(item, 1m);
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player && card.Affliction == null && card.Type == CardType.Attack)
//         {
//             await CardCmd.Afflict<Entangled>(card, 1m);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         IEnumerable<CardModel> enumerable = oldOwner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Affliction is Entangled);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.ClearAffliction(item);
//         }
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         if (!(card.Affliction is Entangled) || card.Owner != Owner.Player)
//         {
//             modifiedCost = originalCost;
//             return false;
//         }
//         modifiedCost = originalCost + (decimal)Amount;
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TangledPower;

impl Hooks<PowerRef> for TangledPower {}

impl PowerBehavior for TangledPower {
    fn ported(&self) -> bool {
        false
    }
}
