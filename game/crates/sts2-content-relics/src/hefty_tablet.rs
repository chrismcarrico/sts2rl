// PORT-STATUS: done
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

// DROPPED: CardChoiceHistoryEntry bookkeeping (run history only).
// MP-OK: `GetEntry(Owner.NetId)` is in that run-history bookkeeping.

impl Hooks<RelicRef> for HeftyTablet {}

impl RelicBehavior for HeftyTablet {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner.Character.CardPool`
        let pool = cx.player(cx.owner(_me)).character.def().card_pool.expect("Character.CardPool");
        let options = CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::Uniform, CardFilter::Rarity(CardRarity::Rare))
            .with_flags(CardCreationFlags::NO_UPGRADE_ROLL);
        let count = cx.relic_var(RelicId::HeftyTablet, Var::Cards).trunc_i32();
        let options2 = rewards::create_for_reward(cx, cx.owner(_me), count as usize, &options)?;
        let chosen = CardSelectCmd::from_choose_a_card_screen(cx, cx.owner(_me), &options2, true)?;
        let mut list = vec![run::create_card(cx.g, cx.owner(_me), CardId::Injury)];
        if let Some(chosen) = chosen {
            list.insert(0, chosen);
        }
        CardPileCmd::add_many(cx, &list, PileType::Deck, CardPilePosition::Bottom, None)?;
        Ok(())
    }
}
