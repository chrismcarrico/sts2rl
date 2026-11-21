// PORT-STATUS: done
//! `LeadPaperweight` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LeadPaperweight.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LeadPaperweight : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task AfterObtained()
//     {
//         CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(ModelDb.CardPool<ColorlessCardPool>()), CardCreationSource.Other, CardRarityOddsType.RegularEncounter);
//         List<CardModel> options2 = (from c in CardFactory.CreateForReward(Owner, 2, options)
//             select c.Card).ToList();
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

pub struct LeadPaperweight;

// DROPPED: CardChoiceHistoryEntry bookkeeping (run history only).
// MP-OK: `GetEntry(Owner.NetId)` is in that run-history bookkeeping.

impl Hooks<RelicRef> for LeadPaperweight {}

impl RelicBehavior for LeadPaperweight {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let options = CardCreationOptions::pools(vec![CardPoolId::ColorlessCardPool], CardCreationSource::Other, CardRarityOddsType::RegularEncounter, CardFilter::None);
        let options2 = rewards::create_for_reward(cx, cx.owner(_me), 2, &options)?;
        let chosen = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(_me), &options2, true)?;
        if let Some(chosen) = chosen {
            CardPileCmd::add_to(cx, chosen, PileType::Deck)?;
        }
        Ok(())
    }
}
