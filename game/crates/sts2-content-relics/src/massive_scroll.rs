// PORT-STATUS: stub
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

pub struct MassiveScroll;

impl Hooks<RelicRef> for MassiveScroll {}

impl RelicBehavior for MassiveScroll {
    fn ported(&self) -> bool {
        false
    }
}
