// PORT-STATUS: done
//! `ScrollBoxes` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ScrollBoxes.cs`
//
// Other overrides: Rarity, IsAllowedAtNeow, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ScrollBoxes : RelicModel
// {
//     private const int _clawBundleChancePercent = 1;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool IsAllowedAtNeow(Player player)
//     {
//         if (CanGenerateBundles(player))
//         {
//             return base.IsAllowedAtNeow(player);
//         }
//         return false;
//     }
//     public override async Task AfterObtained()
//     {
//         List<IReadOnlyList<CardModel>> list = GenerateRandomBundles(Owner);
//         List<IReadOnlyList<CardModel>> list2 = new List<IReadOnlyList<CardModel>>();
//         foreach (IReadOnlyList<CardModel> item in list)
//         {
//             list2.Add(item.Select((CardModel c) => Owner.RunState.CreateCard(c, Owner)).ToList());
//         }
//         foreach (CardModel item2 in await CardSelectCmd.FromChooseABundleScreen(Owner, list2))
//         {
//             await CardPileCmd.Add(item2, PileType.Deck);
//         }
//     }
//     public static bool CanGenerateBundles(Player player)
//     {
//         IEnumerable<CardModel> unlockedCards = GetCardPool(player.Character).GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint);
//         int num = unlockedCards.Count((CardModel c) => c.Rarity == CardRarity.Common);
//         int num2 = unlockedCards.Count((CardModel c) => c.Rarity == CardRarity.Uncommon);
//         if (num >= 4)
//         {
//             return num2 >= 2;
//         }
//         return false;
//     }
//     public static List<IReadOnlyList<CardModel>> GenerateRandomBundles(Player player)
//     {
//         Rng rewards = player.PlayerRng.Rewards;
//         bool flag = player.Character is Defect;
//         CardPoolModel cardPool = GetCardPool(player.Character);
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(cardPool), (CardModel c) => c.Rarity == CardRarity.Common).WithFlags(CardCreationFlags.NoRarityModification);
//         options = Hook.ModifyCardRewardCreationOptions(player.RunState, player, options);
//         CardCreationOptions options2 = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(cardPool), (CardModel c) => c.Rarity == CardRarity.Uncommon).WithFlags(CardCreationFlags.NoRarityModification);
//         options2 = Hook.ModifyCardRewardCreationOptions(player.RunState, player, options2);
//         List<CardModel> source = options.GetPossibleCards(player).ToList();
//         List<CardModel> source2 = options2.GetPossibleCards(player).ToList();
//         List<IReadOnlyList<CardModel>> list = new List<IReadOnlyList<CardModel>>();
//         HashSet<ModelId> usedCardIds = new HashSet<ModelId>();
//         for (int num = 0; num < 2; num++)
//         {
//             if (flag && rewards.NextInt(100) < 1)
//             {
//                 CardModel cardModel = ModelDb.Card<Claw>();
//                 list.Add(new _003C_003Ez__ReadOnlyArray<CardModel>(new CardModel[3] { cardModel, cardModel, cardModel }));
//                 continue;
//             }
//             List<CardModel> list2 = new List<CardModel>();
//             List<CardModel> list3 = source.Where((CardModel c) => !usedCardIds.Contains(c.Id)).ToList();
//             for (int num2 = 0; num2 < 2; num2++)
//             {
//                 CardModel cardModel2 = rewards.NextItem(list3);
//                 list2.Add(cardModel2);
//                 usedCardIds.Add(cardModel2.Id);
//                 list3.Remove(cardModel2);
//             }
//             List<CardModel> items = source2.Where((CardModel c) => !usedCardIds.Contains(c.Id)).ToList();
//             CardModel cardModel3 = rewards.NextItem(items);
//             list2.Add(cardModel3);
//             usedCardIds.Add(cardModel3.Id);
//             list.Add(list2);
//         }
//         return list;
//     }
//     private static CardPoolModel GetCardPool(CharacterModel character)
//     {
//         if (TestMode.IsOn && character is Deprived)
//         {
//             return ModelDb.Character<Ironclad>().CardPool;
//         }
//         return character.CardPool;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ScrollBoxes;

/// `_clawBundleChancePercent`
const CLAW_BUNDLE_CHANCE_PERCENT: i32 = 1;

/// `GetCardPool(character)`: the character's pool (the `TestMode.IsOn && Deprived` branch is test-only).
fn get_card_pool(g: &Game, player: PlayerId) -> CardPoolId {
    g.player(player).character.def().card_pool.expect("character has a card pool")
}

/// The `player` of `IsAllowedAtNeow(Player player)`.
// MP-APPROX: `RelicBehavior::is_allowed_at_neow` does not receive the player; Neow asks while its event
// runs, so the event's owner is that player (the first player outside an event).
fn neow_player(g: &Game) -> PlayerId {
    if g.in_run() && g.run().event.is_some() {
        event::owner(g)
    } else {
        PlayerId::P0
    }
}

/// `CanGenerateBundles(player)`
pub fn can_generate_bundles(g: &Game, player: PlayerId) -> bool {
    // MP: `GetCardPool(player.Character)`
    let unlocked_cards = CardFactory::unlocked_cards_for(g, get_card_pool(g, player));
    let num = unlocked_cards.iter().filter(|c| c.def().rarity == CardRarity::Common).count();
    let num2 = unlocked_cards.iter().filter(|c| c.def().rarity == CardRarity::Uncommon).count();
    if num >= 4 {
        return num2 >= 2;
    }
    false
}

/// `GenerateRandomBundles(player)`
pub fn generate_random_bundles(cx: &mut Cx, player: PlayerId) -> R<Vec<Vec<CardId>>> {
    // MP: `player.Character is Defect`, `player.PlayerRng.Rewards`, hooks for `player`
    let flag = cx.player(player).character == CharacterId::Defect;
    let card_pool = get_card_pool(cx.g, player);
    let mut options = CardCreationOptions::for_non_combat_with_uniform_odds(vec![card_pool], CardFilter::Rarity(CardRarity::Common)).with_flags(CardCreationFlags::NO_RARITY_MODIFICATION);
    hook::modify_card_reward_creation_options(cx, player, &mut options)?;
    let mut options2 = CardCreationOptions::for_non_combat_with_uniform_odds(vec![card_pool], CardFilter::Rarity(CardRarity::Uncommon)).with_flags(CardCreationFlags::NO_RARITY_MODIFICATION);
    hook::modify_card_reward_creation_options(cx, player, &mut options2)?;
    // MP: `GetPossibleCards(player)`: the pool follows the player count.
    let source: Vec<CardId> = options.possible_cards_for(cx.g);
    let source2: Vec<CardId> = options2.possible_cards_for(cx.g);
    let mut list: Vec<Vec<CardId>> = Vec::new();
    let mut used_card_ids: Vec<CardId> = Vec::new();
    for _ in 0..2 {
        if flag && cx.player_rng(player, PStream::Rewards).next_int(100) < CLAW_BUNDLE_CHANCE_PERCENT {
            list.push(vec![CardId::Claw, CardId::Claw, CardId::Claw]);
            continue;
        }
        let mut list2: Vec<CardId> = Vec::new();
        let mut list3: Vec<CardId> = source.iter().copied().filter(|c| !used_card_ids.contains(c)).collect();
        for _ in 0..2 {
            // `NextItem` of an empty list returns null and the C# then throws; `CanGenerateBundles` guards it at Neow.
            let card_model2 = cx.player_rng(player, PStream::Rewards).next_item(&list3).expect("no common card left for a bundle");
            list2.push(card_model2);
            used_card_ids.push(card_model2);
            if let Some(i) = list3.iter().position(|c| *c == card_model2) {
                list3.remove(i);
            }
        }
        let items: Vec<CardId> = source2.iter().copied().filter(|c| !used_card_ids.contains(c)).collect();
        let card_model3 = cx.player_rng(player, PStream::Rewards).next_item(&items).expect("no uncommon card left for a bundle");
        list2.push(card_model3);
        used_card_ids.push(card_model3);
        list.push(list2);
    }
    Ok(list)
}

impl Hooks<RelicRef> for ScrollBoxes {}

impl RelicBehavior for ScrollBoxes {
    fn is_allowed_at_neow(&self, g: &Game) -> bool {
        if can_generate_bundles(g, neow_player(g)) {
            // `base.IsAllowedAtNeow(player)` = `IsAllowed(runState)`
            return self.is_allowed(g);
        }
        false
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let list = generate_random_bundles(cx, cx.owner(_me))?;
        let mut list2: Vec<Vec<CardUid>> = Vec::new();
        for item in &list {
            list2.push(item.iter().map(|c| run::create_card(cx.g, cx.owner(_me), *c)).collect());
        }
        // `FromChooseABundleScreen` returns the chosen bundle's cards (nothing if there was nothing to choose).
        if let Some(i) = CardSelectCmd::from_choose_a_bundle_screen(cx, cx.owner(_me), &list2)? {
            for &item2 in &list2[i] {
                CardPileCmd::add_to(cx, item2, PileType::Deck)?;
            }
        }
        Ok(())
    }
}
