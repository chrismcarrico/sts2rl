// PORT-STATUS: stub
//! `ArtOfWar` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ArtOfWar.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd, AfterEnergyReset, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ArtOfWar : RelicModel
// {
//     private bool _anyAttacksPlayedLastTurn;
//     private bool _anyAttacksPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     private bool AnyAttacksPlayedLastTurn
//     {
//         get
//         {
//             return _anyAttacksPlayedLastTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _anyAttacksPlayedLastTurn = value;
//         }
//     }
//     private bool AnyAttacksPlayedThisTurn
//     {
//         get
//         {
//             return _anyAttacksPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _anyAttacksPlayedThisTurn = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (Owner != cardPlay.Card.Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         if (AnyAttacksPlayedLastTurn)
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Normal;
//         AnyAttacksPlayedThisTurn = true;
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         AnyAttacksPlayedLastTurn = AnyAttacksPlayedThisTurn;
//         AnyAttacksPlayedThisTurn = false;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (player != Owner)
//         {
//             return;
//         }
//         Status = RelicStatus.Active;
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             if (!AnyAttacksPlayedLastTurn)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//             AnyAttacksPlayedLastTurn = false;
//             AnyAttacksPlayedThisTurn = false;
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         AnyAttacksPlayedLastTurn = false;
//         AnyAttacksPlayedThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ArtOfWar;

impl Hooks<RelicRef> for ArtOfWar {}

impl RelicBehavior for ArtOfWar {
    fn ported(&self) -> bool {
        false
    }
}
