// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
}
