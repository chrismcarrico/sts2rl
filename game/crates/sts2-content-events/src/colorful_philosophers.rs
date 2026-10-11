// PORT-STATUS: stub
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

impl EventBehavior for ColorfulPhilosophers {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
