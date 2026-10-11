// PORT-STATUS: done
//! `Largesse` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Largesse.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Largesse : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public Largesse()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.AnyAlly)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         CardModel cardModel = CardFactory.GetDistinctForCombat(cardPlay.Target.Player, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(cardPlay.Target.Player.UnlockState, cardPlay.Target.Player.RunState.CardMultiplayerConstraint), 1, Owner.RunState.Rng.CombatCardGeneration).FirstOrDefault();
//         if (cardModel != null)
//         {
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Multiplayer only (`CardMultiplayerConstraint.MultiplayerOnly`, targets another player).
pub struct Largesse;

impl Hooks<CardUid> for Largesse {}

// DROPPED: multiplayer only (`OnPlay` generates a colorless card for `cardPlay.Target.Player`).
impl CardBehavior for Largesse {}
