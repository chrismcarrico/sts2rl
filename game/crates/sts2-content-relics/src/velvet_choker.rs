// PORT-STATUS: stub
//! `VelvetChoker` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VelvetChoker.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, ShouldPlay, AfterCardPlayed, AfterRoomEntered, AfterCombatEnd, BeforeSideTurnStart
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VelvetChoker : RelicModel
// {
//     private int _cardsPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter => CombatManager.Instance.IsInProgress;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsCanonical)
//             {
//                 return _cardsPlayedThisTurn;
//             }
//             return 0;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(6),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     private bool ShouldPreventCardPlay => _cardsPlayedThisTurn >= DynamicVars.Cards.IntValue;
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Energy.BaseValue;
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner != Owner)
//         {
//             return true;
//         }
//         return !ShouldPreventCardPlay;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner)
//         {
//             _cardsPlayedThisTurn++;
//         }
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         _cardsPlayedThisTurn = 0;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VelvetChoker;

impl Hooks<RelicRef> for VelvetChoker {}

impl RelicBehavior for VelvetChoker {
    fn ported(&self) -> bool {
        false
    }
}
