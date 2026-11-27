// PORT-STATUS: done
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

/// `UnlockState.CharacterCardPools` (everything unlocked), in `ModelId` order: `StableShuffle` sorts
/// the list before shuffling, so only the sorted order matters.
const CHARACTER_CARD_POOLS: [CardPoolId; 5] =
    [CardPoolId::DefectCardPool, CardPoolId::IroncladCardPool, CardPoolId::NecrobinderCardPool, CardPoolId::RegentCardPool, CardPoolId::SilentCardPool];

impl Hooks<RelicRef> for Kaleidoscope {}

impl RelicBehavior for Kaleidoscope {
    // IsAllowedAtNeow: `base && CharacterCardPools.Count() == AllCharacters.Count()`; every character is unlocked.
    fn is_allowed_at_neow(&self, _g: &Game) -> bool {
        true
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let mut list = Vec::new();
        let reroll_options = CardCreationOptions::for_non_combat_with_default_odds_custom(Vec::new());
        // MP: `Owner` is the relic holder, not the first player
        let own = cx.player(cx.owner(_me)).character.def().card_pool;
        for _ in 0..cx.relic_var(RelicId::Kaleidoscope, Var::Cards).trunc_i32() {
            let mut list2 = Vec::new();
            let mut pools: Vec<CardPoolId> = CHARACTER_CARD_POOLS.iter().copied().filter(|p| Some(*p) != own).collect();
            cx.rng(Stream::Niche).shuffle(&mut pools);
            for item in pools.into_iter().take(3) {
                let options = CardCreationOptions::pools(vec![item], CardCreationSource::Other, CardRarityOddsType::RegularEncounter, CardFilter::None)
                    .with_flags(CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
                let created = rewards::create_for_reward(cx, cx.owner(_me), 1, &options)?;
                list2.push(created[0]);
            }
            list.push(Reward::specific_cards(list2, CardCreationSource::Other, reroll_options.clone()));
        }
        rewards::offer_custom(cx, cx.owner(_me), list)
    }
}
