// PORT-STATUS: done
//! `GlassEye` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GlassEye.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GlassEye : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task AfterObtained()
//     {
//         List<Reward> list = new List<Reward>();
//         CardRarity[] array = new CardRarity[5]
//         {
//             CardRarity.Common,
//             CardRarity.Common,
//             CardRarity.Uncommon,
//             CardRarity.Uncommon,
//             CardRarity.Rare
//         };
//         CardRarity[] array2 = array;
//         foreach (CardRarity rarity in array2)
//         {
//             CardCreationOptions options = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), (CardModel c) => c.Rarity == rarity).WithFlags(CardCreationFlags.NoRarityModification);
//             list.Add(new CardReward(options, 3, Owner));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GlassEye;

impl Hooks<RelicRef> for GlassEye {}

impl RelicBehavior for GlassEye {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner` is the relic holder, not the first player
        let pool = cx.player(cx.owner(_me)).character.def().card_pool.expect("Character.CardPool");
        let mut list = Vec::new();
        for rarity in [CardRarity::Common, CardRarity::Common, CardRarity::Uncommon, CardRarity::Uncommon, CardRarity::Rare] {
            let options = CardCreationOptions::for_non_combat_with_uniform_odds(vec![pool], CardFilter::Rarity(rarity)).with_flags(CardCreationFlags::NO_RARITY_MODIFICATION);
            list.push(Reward::cards(options, 3));
        }
        rewards::offer_custom(cx, cx.owner(_me), list)
    }
}
