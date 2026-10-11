// PORT-STATUS: stub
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

impl Hooks<RelicRef> for LeadPaperweight {}

impl RelicBehavior for LeadPaperweight {
    fn ported(&self) -> bool {
        false
    }
}
