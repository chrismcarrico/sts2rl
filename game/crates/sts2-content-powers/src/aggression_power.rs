// PORT-STATUS: stub
//! `AggressionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AggressionPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AggressionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         CardPile pile = PileType.Discard.GetPile(Owner.Player);
//         IEnumerable<CardModel> source = pile.Cards.Where((CardModel c) => c.Type == CardType.Attack);
//         IEnumerable<CardModel> enumerable = source.ToList().UnstableShuffle(Owner.Player.RunState.Rng.CombatCardSelection).Take(Amount);
//         foreach (CardModel card in enumerable)
//         {
//             await CardPileCmd.Add(card, PileType.Hand);
//             if (card.IsUpgradable)
//             {
//                 CardCmd.Upgrade(card);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AggressionPower;

impl Hooks<PowerRef> for AggressionPower {}

impl PowerBehavior for AggressionPower {
    fn ported(&self) -> bool {
        false
    }
}
