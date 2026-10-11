// PORT-STATUS: stub
//! `HeftyTablet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HeftyTablet.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HeftyTablet : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Injury>();
//     public override async Task AfterObtained()
//     {
//         CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), CardCreationSource.Other, CardRarityOddsType.Uniform, (CardModel c) => c.Rarity == CardRarity.Rare).WithFlags(CardCreationFlags.NoUpgradeRoll);
//         List<CardModel> options2 = (from r in CardFactory.CreateForReward(Owner, DynamicVars.Cards.IntValue, options)
//             select r.Card).ToList();
//         CardModel chosenCard = await CardSelectCmd.FromChooseACardScreen(new BlockingPlayerChoiceContext(), options2, Owner, canSkip: true);
//         List<CardModel> list = new List<CardModel>(1) { Owner.RunState.CreateCard<Injury>(Owner) };
//         if (chosenCard != null)
//         {
//             list.Insert(0, chosenCard);
//         }
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(list, PileType.Deck));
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

pub struct HeftyTablet;

impl Hooks<RelicRef> for HeftyTablet {}

impl RelicBehavior for HeftyTablet {
    fn ported(&self) -> bool {
        false
    }
}
