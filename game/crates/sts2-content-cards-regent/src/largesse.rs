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


/// Multiplayer only (`CardMultiplayerConstraint.MultiplayerOnly`, `TargetType.AnyAlly`): the target is a
/// teammate, who gets a random colorless card in hand.
pub struct Largesse;

impl Hooks<CardUid> for Largesse {}

impl CardBehavior for Largesse {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        // MP: the card is generated for (and owned by) `cardPlay.Target.Player`, with the run's shared
        // `CombatCardGeneration` stream.
        let target_player = cx.player_of(target).expect("cardPlay.Target.Player");
        // MP: `GetUnlockedCards(unlockState, RunState.CardMultiplayerConstraint)`.
        let pool = CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool);
        let card_model = CardFactory::get_distinct_for_combat(cx.g, target_player, &pool, 1, Stream::CombatCardGeneration).first().copied();
        if let Some(card_model) = card_model {
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, card_model);
            }
            // MP: `creator` is `Owner`, the player who played the card (the card is the target's).
            let creator = Some(cx.owner(me));
            CardPileCmd::add_generated_cards_to_combat_by(cx, &[card_model], PileType::Hand, creator, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
