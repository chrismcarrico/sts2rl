// PORT-STATUS: done
//! `TheFutureOfPotions` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TheFutureOfPotions.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TheFutureOfPotions : EventModel
// {
//     private const string _choiceKey = "THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION";
//     private const string _potionKey = "Potion";
//     private const string _rarityKey = "Rarity";
//     private const string _typeKey = "Type";
//     private Dictionary<PotionModel, CardType>? _cardTypes;
//     private LocString ChoiceTitle => new LocString("events", "THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION.title");
//     private LocString ChoiceDescription => new LocString("events", "THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION.description");
//     private Dictionary<PotionModel, CardType> PotionToCardType
//     {
//         get
//         {
//             AssertMutable();
//             if (_cardTypes == null)
//             {
//                 _cardTypes = new Dictionary<PotionModel, CardType>();
//                 foreach (PotionModel potion in Owner.Potions)
//                 {
//                     int num = 3;
//                     List<CardType> list = new List<CardType>(num);
//                     CollectionsMarshal.SetCount(list, num);
//                     Span<CardType> span = CollectionsMarshal.AsSpan(list);
//                     int num2 = 0;
//                     span[num2] = CardType.Attack;
//                     num2++;
//                     span[num2] = CardType.Skill;
//                     num2++;
//                     span[num2] = CardType.Power;
//                     List<CardType> list2 = list;
//                     if (potion.Rarity == PotionRarity.Common || potion.Rarity == PotionRarity.Token)
//                     {
//                         list2.Remove(CardType.Power);
//                     }
//                     _cardTypes.Add(potion, Rng.NextItem(list2));
//                 }
//             }
//             return _cardTypes;
//         }
//     }
//     public override IEnumerable<LocString> GameInfoOptions
//     {
//         get
//         {
//             List<LocString> list = base.GameInfoOptions.ToList();
//             if (list.Count != 2)
//             {
//                 throw new InvalidOperationException("TheFutureOfPotions must've changed loc format, please update its\nGameInfoOptions method.");
//             }
//             LocString locString = list.First((LocString o) => o.LocEntryKey.EndsWith(".title"));
//             locString.Add("Rarity", "[rarity]");
//             LocString locString2 = list.First((LocString o) => o.LocEntryKey.EndsWith(".description"));
//             locString2.Add("Potion", "[potion]");
//             locString2.Add("Rarity", "[same-rarity]");
//             locString2.Add("Type", "[card of random type]");
//             return list;
//         }
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Potions.Count() >= 2);
//     }
//     protected override Task BeforeEventStarted(bool isPreFinished)
//     {
//         Owner.CanRemovePotions = false;
//         return Task.CompletedTask;
//     }
//     protected override void OnEventFinished()
//     {
//         Owner.CanRemovePotions = true;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         List<PotionModel> list2 = Owner.Potions.ToList();
//         int num = Mathf.Min(3, list2.Count);
//         for (int i = 0; i < num; i++)
//         {
//             PotionModel potion = list2[i];
//             LocString choiceTitle = ChoiceTitle;
//             choiceTitle.Add("Rarity", potion.Rarity.ToLocString().GetFormattedText());
//             LocString choiceDescription = ChoiceDescription;
//             choiceDescription.Add("Potion", potion.Title.GetFormattedText());
//             choiceDescription.Add("Rarity", GetCardRarity(potion).ToLocString().GetFormattedText());
//             choiceDescription.Add("Type", PotionToCardType[potion].ToLocString().GetFormattedText());
//             list.Add(new EventOption(this, async () =>
//             {
//                 await Trade(potion);
//             }, choiceTitle, choiceDescription, "THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION", potion.HoverTips).ThatHasDynamicTitle());
//         }
//         return list;
//     }
//     private async Task Trade(PotionModel potion)
//     {
//         CardRarity targetRarity = GetCardRarity(potion);
//         await PotionCmd.Discard(potion);
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), (CardModel c) => c.Rarity == targetRarity && c.Type == PotionToCardType[potion]).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         CardReward reward = new CardReward(options, 3, Owner);
//         reward.AfterGenerated += UpgradeCardsInReward;
//         await RewardsCmd.OfferCustom(Owner, new List<Reward>(1) { reward });
//         await Done();
//         void UpgradeCardsInReward()
//         {
//             foreach (CardModel card in reward.Cards)
//             {
//                 CardCmd.Upgrade(card);
//             }
//         }
//     }
//     private Task Done()
//     {
//         SetEventFinished(L10NLookup("THE_FUTURE_OF_POTIONS.pages.DONE.description"));
//         return Task.CompletedTask;
//     }
//     private CardRarity GetCardRarity(PotionModel potion)
//     {
//         switch (potion.Rarity)
//         {
//         case PotionRarity.Rare:
//         case PotionRarity.Event:
//             return CardRarity.Rare;
//         case PotionRarity.Uncommon:
//             return CardRarity.Uncommon;
//         case PotionRarity.Common:
//         case PotionRarity.Token:
//             return CardRarity.Common;
//         default:
//             throw new InvalidOperationException($"Potion {potion.Id.Entry} has invalid rarity {potion.Rarity}");
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::potions;

pub struct TheFutureOfPotions;

// DROPPED: `GameInfoOptions` (text). `ChoiceTitle` / `ChoiceDescription`'s `Rarity` / `Potion` / `Type`
// variables are display data on each option (`with_title_var` / `with_description_var`).

/// `GetCardRarity(potion)`
fn get_card_rarity(potion: PotionId) -> CardRarity {
    match potion.def().rarity {
        PotionRarity::Rare | PotionRarity::Event => CardRarity::Rare,
        PotionRarity::Uncommon => CardRarity::Uncommon,
        PotionRarity::Common | PotionRarity::Token => CardRarity::Common,
        #[allow(unreachable_patterns)]
        other => panic!("Potion {potion:?} has invalid rarity {other:?}"),
    }
}

/// `PotionRarity.ToLocString()`: the `gameplay_ui` entry `POTION_RARITY.<this>`.
fn potion_rarity_key(r: PotionRarity) -> &'static str {
    match r {
        PotionRarity::Common => "COMMON",
        PotionRarity::Uncommon => "UNCOMMON",
        PotionRarity::Rare => "RARE",
        PotionRarity::Event => "EVENT",
        _ => "TOKEN",
    }
}

/// `CardRarity.ToLocString()` for the rarities `GetCardRarity` returns: `CARD_RARITY.<this>`.
fn card_rarity_key(r: CardRarity) -> &'static str {
    match r {
        CardRarity::Rare => "RARE",
        CardRarity::Uncommon => "UNCOMMON",
        _ => "COMMON",
    }
}

/// `CardType.ToLocString()` for the types `PotionToCardType` rolls: `CARD_TYPE.<this>`.
fn card_type_key(t: CardType) -> &'static str {
    match t {
        CardType::Attack => "ATTACK",
        CardType::Skill => "SKILL",
        _ => "POWER",
    }
}

/// `PotionToCardType` (built on first access): one `Rng.NextItem` per potion in the belt, in slot order.
fn potion_to_card_type(cx: &mut Cx, owned: &[(u8, PotionId)]) -> Vec<CardType> {
    let mut card_types = Vec::new();
    for &(_, potion) in owned {
        let mut list2 = vec![CardType::Attack, CardType::Skill, CardType::Power];
        if matches!(potion.def().rarity, PotionRarity::Common | PotionRarity::Token) {
            list2.retain(|t| *t != CardType::Power);
        }
        card_types.push(event::with_rng(cx, |r| r.next_item(&list2)).expect("non-empty"));
    }
    card_types
}

impl EventBehavior for TheFutureOfPotions {
    fn before_event_started(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        cx.player_mut(me).can_remove_potions = false;
        Ok(())
    }

    fn on_event_finished(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        cx.player_mut(me).can_remove_potions = true;
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Potions.Count() >= 2)`
        g.player_ids().all(|p| potions(g, p).len() >= 2)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let list2 = potions(cx.g, event::owner(cx.g));
        let num = list2.len().min(3);
        if num == 0 {
            // `SetEventState` with no options: the event is finished (`PotionToCardType` is never built).
            return event::finish(cx, "THE_FUTURE_OF_POTIONS.pages.INITIAL.description");
        }
        // The first option's description reads `PotionToCardType[potion]`, which rolls a type for every potion.
        let card_types = potion_to_card_type(cx, &list2);
        let list: Vec<EventOption> = (0..num)
            .map(|i| {
                let potion = list2[i].1;
                // `choiceTitle.Add("Rarity", potion.Rarity.ToLocString())`, `choiceDescription.Add("Potion" / "Rarity" / "Type", ..)`
                EventOption::new("THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION")
                    .with_title_var("Rarity", format!("@gameplay_ui:POTION_RARITY.{}", potion_rarity_key(potion.def().rarity)))
                    .with_description_var("Potion", potion.title())
                    .with_description_var("Rarity", format!("@gameplay_ui:CARD_RARITY.{}", card_rarity_key(get_card_rarity(potion))))
                    .with_description_var("Type", format!("@gameplay_ui:CARD_TYPE.{}", card_type_key(card_types[i])))
            })
            .collect();
        let pick = event::choose_option(cx, me, "THE_FUTURE_OF_POTIONS.pages.INITIAL.description", &list)?;
        // Trade(potion)
        let (slot, potion) = list2[pick];
        let target_rarity = get_card_rarity(potion);
        PotionCmd::discard(cx, me, slot)?;
        let pool = cx.player(me).character.def().card_pool.expect("character has a card pool");
        let options = CardCreationOptions::for_non_combat_with_uniform_odds(vec![pool], CardFilter::TypeAndRarity(card_types[pick], target_rarity))
            .with_flags(CardCreationFlags::NO_RARITY_MODIFICATION | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
        // `reward.AfterGenerated += UpgradeCardsInReward`
        let reward = Reward::cards(options, 3).upgrading_after_generated();
        rewards::offer_custom(cx, me, vec![reward])?;
        // Done
        event::finish(cx, "THE_FUTURE_OF_POTIONS.pages.DONE.description")
    }
}
