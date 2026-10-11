// PORT-STATUS: stub
//! `Kaleidoscope` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Kaleidoscope.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, IsAllowedAtNeow, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Kaleidoscope : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override bool IsAllowedAtNeow(Player player)
//     {
//         if (base.IsAllowedAtNeow(player))
//         {
//             return player.UnlockState.CharacterCardPools.Count() == ModelDb.AllCharacters.Count();
//         }
//         return false;
//     }
//     public override async Task AfterObtained()
//     {
//         List<Reward> list = new List<Reward>();
//         CardCreationOptions rerollOptions = CardCreationOptions.ForNonCombatWithDefaultOdds(Array.Empty<CardModel>());
//         for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//         {
//             List<CardModel> list2 = new List<CardModel>();
//             IEnumerable<CardPoolModel> enumerable = Owner.UnlockState.CharacterCardPools.Where((CardPoolModel p) => p != Owner.Character.CardPool).ToList().StableShuffle(Owner.RunState.Rng.Niche)
//                 .Take(3);
//             foreach (CardPoolModel item in enumerable)
//             {
//                 CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(item), CardCreationSource.Other, CardRarityOddsType.RegularEncounter).WithFlags(CardCreationFlags.NoCardPoolModifications);
//                 list2.Add(CardFactory.CreateForReward(Owner, 1, options).First().Card);
//             }
//             list.Add(new CardReward(list2, CardCreationSource.Other, Owner, rerollOptions));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Kaleidoscope;

impl Hooks<RelicRef> for Kaleidoscope {}

impl RelicBehavior for Kaleidoscope {
    fn ported(&self) -> bool {
        false
    }
}
