// PORT-STATUS: done
//! `Orrery` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Orrery.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Orrery : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(5));
//     public override async Task AfterObtained()
//     {
//         List<Reward> list = new List<Reward>();
//         CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), CardCreationSource.Other, CardRarityOddsType.RegularEncounter);
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             list.Add(new CardReward(options, 3, Owner));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Orrery;

impl Hooks<RelicRef> for Orrery {}

impl RelicBehavior for Orrery {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let mut list = Vec::new();
        // MP: `Owner.Character.CardPool`
        let pool = cx.player(cx.owner(_me)).character.def().card_pool.expect("card pool");
        let options = CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::RegularEncounter, CardFilter::None);
        for _ in 0..cx.relic_var(RelicId::Orrery, Var::Cards).trunc_i32() {
            list.push(Reward::cards(options.clone(), 3));
        }
        rewards::offer_custom(cx, cx.owner(_me), list)
    }
}
