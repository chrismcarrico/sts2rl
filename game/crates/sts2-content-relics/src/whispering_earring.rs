// PORT-STATUS: stub
//! `WhisperingEarring` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WhisperingEarring.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterAutoPrePlayPhaseEnteredLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WhisperingEarring : RelicModel
// {
//     public const int maxCardsToPlay = 13;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Energy.BaseValue;
//     }
//     public override async Task AfterAutoPrePlayPhaseEnteredLate(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner)
//         {
//             return;
//         }
//         ICombatState combatState = player.Creature.CombatState;
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return;
//         }
//         Flash();
//         bool flag;
//         {
//             int cardsPlayed = 0;
//             int startTurn = Owner.PlayerCombatState.TurnNumber;
//             for (; cardsPlayed < 13; cardsPlayed++)
//             {
//                 if (CombatManager.Instance.IsOverOrEnding)
//                 {
//                     break;
//                 }
//                 if (CombatManager.Instance.IsPlayerReadyToEndTurn(player))
//                 {
//                     break;
//                 }
//                 if (Owner.PlayerCombatState.TurnNumber != startTurn)
//                 {
//                     break;
//                 }
//                 CardPile pile = PileType.Hand.GetPile(Owner);
//                 CardModel card = pile.Cards.FirstOrDefault((CardModel c) => c.CanPlay());
//                 if (card == null)
//                 {
//                     break;
//                 }
//                 Creature target = GetTarget(card, combatState);
//                 await card.SpendResources();
//                 await CardCmd.AutoPlay(choiceContext, card, target, AutoPlayType.Default, skipXCapture: true);
//             }
//             flag = cardsPlayed >= 13;
//             if (cardsPlayed == 0)
//             {
//                 return;
//             }
//         }
//         LocString line = (flag ? new LocString("relics", "WHISPERING_EARRING.warning") : new LocString("relics", "WHISPERING_EARRING.approval"));
//         TalkCmd.Play(line, Owner.Creature, VfxColor.Purple);
//     }
//     private Creature? GetTarget(CardModel card, ICombatState combatState)
//     {
//         Rng combatTargets = Owner.RunState.Rng.CombatTargets;
//         return card.TargetType switch
//         {
//             TargetType.AnyEnemy => combatState.HittableEnemies.FirstOrDefault(),
//             TargetType.AnyAlly => combatTargets.NextItem(combatState.Allies.Where((Creature c) => c != null && c.IsAlive && c.IsPlayer && c != Owner.Creature)),
//             TargetType.AnyPlayer => Owner.Creature,
//             _ => null,
//         };
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WhisperingEarring;

impl Hooks<RelicRef> for WhisperingEarring {}

impl RelicBehavior for WhisperingEarring {
    fn ported(&self) -> bool {
        false
    }
}
