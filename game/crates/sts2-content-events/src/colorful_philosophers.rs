// PORT-STATUS: done
//! `ColorfulPhilosophers` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/ColorfulPhilosophers.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class ColorfulPhilosophers : EventModel
// {
//     private static IEnumerable<CardPoolModel> CardPoolColorOrder => new _003C_003Ez__ReadOnlyArray<CardPoolModel>(new CardPoolModel[5]
//     {
//         ModelDb.CardPool<NecrobinderCardPool>(),
//         ModelDb.CardPool<IroncladCardPool>(),
//         ModelDb.CardPool<RegentCardPool>(),
//         ModelDb.CardPool<SilentCardPool>(),
//         ModelDb.CardPool<DefectCardPool>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.UnlockState.CharacterCardPools.Count() > 1);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         CharacterModel character = Owner.Character;
//         List<CardPoolModel> list2 = Owner.UnlockState.CharacterCardPools.ToList();
//         foreach (CardPoolModel cardPool in CardPoolColorOrder)
//         {
//             if (character.CardPool != cardPool && list2.Contains(cardPool))
//             {
//                 list.Add(new EventOption(this, () => OfferRewards(cardPool), "COLORFUL_PHILOSOPHERS.pages.INITIAL.options." + cardPool.EnergyColorName.ToUpperInvariant()));
//             }
//         }
//         int num = Mathf.Min(3, list.Count);
//         while (list.Count > num)
//         {
//             list.RemoveAt(Rng.NextInt(list.Count));
//         }
//         return list;
//     }
//     private async Task OfferRewards(CardPoolModel pool)
//     {
//         CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(pool), CardCreationSource.Other, CardRarityOddsType.Uniform, (CardModel c) => c.Rarity == CardRarity.Common).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         CardCreationOptions options2 = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(pool), CardCreationSource.Other, CardRarityOddsType.Uniform, (CardModel c) => c.Rarity == CardRarity.Uncommon).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         CardCreationOptions options3 = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(pool), CardCreationSource.Other, CardRarityOddsType.Uniform, (CardModel c) => c.Rarity == CardRarity.Rare).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         await RewardsCmd.OfferCustom(Owner, new List<Reward>(3)
//         {
//             new CardReward(options, DynamicVars.Cards.IntValue, Owner),
//             new CardReward(options2, DynamicVars.Cards.IntValue, Owner),
//             new CardReward(options3, DynamicVars.Cards.IntValue, Owner)
//         });
//         SetEventFinished(L10NLookup("COLORFUL_PHILOSOPHERS.pages.DONE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ColorfulPhilosophers;

/// `CardPoolColorOrder`, with each pool's `EnergyColorName.ToUpperInvariant()`.
const CARD_POOL_COLOR_ORDER: [(CardPoolId, &str); 5] = [
    (CardPoolId::NecrobinderCardPool, "NECROBINDER"),
    (CardPoolId::IroncladCardPool, "IRONCLAD"),
    (CardPoolId::RegentCardPool, "REGENT"),
    (CardPoolId::SilentCardPool, "SILENT"),
    (CardPoolId::DefectCardPool, "DEFECT"),
];

impl EventBehavior for ColorfulPhilosophers {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Cards", dec!(3));
        Ok(())
    }

    // MP-OK: IsAllowed `runState.Players.All(p => p.UnlockState.CharacterCardPools.Count() > 1)`:
    // every character is unlocked for every player, so always true.

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions. `Owner.UnlockState.CharacterCardPools` holds all five pools.
        let own = cx.player(me).character.def().card_pool;
        let mut list: Vec<(CardPoolId, EventOption)> = Vec::new();
        for (pool, color) in CARD_POOL_COLOR_ORDER {
            if own != Some(pool) {
                list.push((pool, EventOption::new(format!("COLORFUL_PHILOSOPHERS.pages.INITIAL.options.{color}"))));
            }
        }
        let num = list.len().min(3);
        while list.len() > num {
            let n = list.len() as i32;
            let i = event::with_rng(cx, |r| r.next_int(n));
            list.remove(i as usize);
        }
        let options: Vec<EventOption> = list.iter().map(|(_, o)| o.clone()).collect();
        let pick = event::choose_option(cx, me, "COLORFUL_PHILOSOPHERS.pages.INITIAL.description", &options)?;
        // OfferRewards(pool)
        let pool = list[pick].0;
        let cards = event::var_int(cx.g, "Cards") as usize;
        let rewards: Vec<Reward> = [CardRarity::Common, CardRarity::Uncommon, CardRarity::Rare]
            .into_iter()
            .map(|rarity| {
                let options = CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::Uniform, CardFilter::Rarity(rarity))
                    .with_flags(CardCreationFlags::NO_RARITY_MODIFICATION | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
                Reward::cards(options, cards)
            })
            .collect();
        rewards::offer_custom(cx, me, rewards)?;
        event::finish(cx, "COLORFUL_PHILOSOPHERS.pages.DONE.description")
    }
}
