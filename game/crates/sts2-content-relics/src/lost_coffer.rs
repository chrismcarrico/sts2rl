// PORT-STATUS: done
//! `LostCoffer` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LostCoffer.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LostCoffer : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     public override async Task AfterObtained()
//     {
//         List<Reward> list = new List<Reward>();
//         CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), CardCreationSource.Other, CardRarityOddsType.RegularEncounter);
//         list.Add(new CardReward(options, 3, Owner));
//         list.Add(new PotionReward(Owner));
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LostCoffer;

impl Hooks<RelicRef> for LostCoffer {}

impl RelicBehavior for LostCoffer {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner` is the relic holder, not the first player
        let pool = cx.player(cx.owner(_me)).character.def().card_pool.expect("Character.CardPool");
        let options = CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::RegularEncounter, CardFilter::None);
        let list = vec![Reward::cards(options, 3), Reward::random_potion()];
        rewards::offer_custom(cx, cx.owner(_me), list)
    }
}
