// PORT-STATUS: done
//! `MassiveScroll` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MassiveScroll.cs`
//
// Other overrides: Rarity, IsAllowed, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MassiveScroll : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.Count > 1;
//     }
//     public override async Task AfterObtained()
//     {
//         IEnumerable<CardModel> customCardPool = from c in ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.RunState.UnlockState, Owner.RunState.CardMultiplayerConstraint).Concat(Owner.Character.CardPool.GetUnlockedCards(Owner.RunState.UnlockState, Owner.RunState.CardMultiplayerConstraint))
//             where c.MultiplayerConstraint == CardMultiplayerConstraint.MultiplayerOnly
//             select c;
//         CardCreationOptions options = new CardCreationOptions(customCardPool, CardCreationSource.Other, CardRarityOddsType.RegularEncounter);
//         List<CardModel> options2 = (from r in CardFactory.CreateForReward(Owner, 3, options)
//             select r.Card).ToList();
//         CardModel chosenCard = await CardSelectCmd.FromChooseACardScreen(new BlockingPlayerChoiceContext(), options2, Owner, canSkip: true);
//         if (chosenCard != null)
//         {
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(chosenCard, PileType.Deck));
//         }
//         foreach (CardModel item in options2)
//         {
//             if (item != chosenCard)
//             {
//                 Owner.RunState.CurrentMapPointHistoryEntry?.GetEntry(Owner.NetId).CardChoices.Add(new CardChoiceHistoryEntry(item, wasPicked: false));
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_a::create_for_reward_for_player_count;

pub struct MassiveScroll;

// DROPPED: CardChoiceHistoryEntry bookkeeping (run history only).
// MP-OK: `GetEntry(Owner.NetId)` is in that run-history bookkeeping.

impl Hooks<RelicRef> for MassiveScroll {}

impl RelicBehavior for MassiveScroll {
    /// `runState.Players.Count > 1`
    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `return runState.Players.Count > 1;`
        g.players.len() > 1
    }
    /// `RelicModel.IsAllowedAtNeow` is `IsAllowed(player.RunState)`.
    fn is_allowed_at_neow(&self, g: &Game) -> bool {
        self.is_allowed(g)
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // Multiplayer only (see `is_allowed`). With one player the custom pool of multiplayer-only cards
        // is rejected by `CardFactory.CreateForReward`, as in C#.
        // MP: `Owner.Character.CardPool`
        let own = cx.player(cx.owner(_me)).character.def().card_pool.expect("Character.CardPool");
        let custom: Vec<CardId> = card_pools_members(CardPoolId::ColorlessCardPool)
            .iter()
            .chain(card_pools_members(own).iter())
            .copied()
            .filter(|c| c.def().mp == MpConstraint::MultiplayerOnly)
            .collect();
        let options = CardCreationOptions::custom(custom, CardCreationSource::Other, CardRarityOddsType::RegularEncounter);
        // MP: `CardFactory.CreateForReward(Owner, 3, options)` keeps multiplayer-only cards with several players.
        let options2 = create_for_reward_for_player_count(cx, cx.owner(_me), 3, &options)?;
        let chosen = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(_me), &options2, true)?;
        if let Some(chosen) = chosen {
            CardPileCmd::add_to(cx, chosen, PileType::Deck)?;
        }
        Ok(())
    }
}
