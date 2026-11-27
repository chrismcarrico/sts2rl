// PORT-STATUS: done
//! `SelfHelpBook` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SelfHelpBook.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SelfHelpBook : EventModel
// {
//     private const string _readTheBackDescriptionKey = "SELF_HELP_BOOK.pages.READ_THE_BACK.description";
//     private const string _readPassageDescriptionKey = "SELF_HELP_BOOK.pages.READ_PASSAGE.description";
//     private const string _readEntireBookDescriptionKey = "SELF_HELP_BOOK.pages.READ_ENTIRE_BOOK.description";
//     private const int _sharpAmount = 2;
//     private const int _nimbleAmount = 2;
//     private const int _swiftAmount = 2;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[6]
//     {
//         new StringVar("Enchantment1", ModelDb.Enchantment<Sharp>().Title.GetFormattedText()),
//         new StringVar("Enchantment2", ModelDb.Enchantment<Nimble>().Title.GetFormattedText()),
//         new StringVar("Enchantment3", ModelDb.Enchantment<Swift>().Title.GetFormattedText()),
//         new IntVar("Enchantment1Amount", 2m),
//         new IntVar("Enchantment2Amount", 2m),
//         new IntVar("Enchantment3Amount", 2m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         bool flag = PlayerHasCardsAvailable<Sharp>(Owner, CardType.Attack);
//         bool flag2 = PlayerHasCardsAvailable<Nimble>(Owner, CardType.Skill);
//         bool flag3 = PlayerHasCardsAvailable<Swift>(Owner, CardType.Power);
//         if (flag | flag2 | flag3)
//         {
//             if (flag)
//             {
//                 list.Add(new EventOption(this, ReadTheBack, "SELF_HELP_BOOK.pages.INITIAL.options.READ_THE_BACK", HoverTipFactory.FromEnchantment<Sharp>(2)));
//             }
//             else
//             {
//                 list.Add(new EventOption(this, null, "SELF_HELP_BOOK.pages.INITIAL.options.READ_THE_BACK_LOCKED"));
//             }
//             if (flag2)
//             {
//                 list.Add(new EventOption(this, ReadPassage, "SELF_HELP_BOOK.pages.INITIAL.options.READ_PASSAGE", HoverTipFactory.FromEnchantment<Nimble>(2)));
//             }
//             else
//             {
//                 list.Add(new EventOption(this, null, "SELF_HELP_BOOK.pages.INITIAL.options.READ_PASSAGE_LOCKED"));
//             }
//             if (flag3)
//             {
//                 list.Add(new EventOption(this, ReadEntireBook, "SELF_HELP_BOOK.pages.INITIAL.options.READ_ENTIRE_BOOK", HoverTipFactory.FromEnchantment<Swift>(2)));
//             }
//             else
//             {
//                 list.Add(new EventOption(this, null, "SELF_HELP_BOOK.pages.INITIAL.options.READ_ENTIRE_BOOK_LOCKED"));
//             }
//         }
//         else
//         {
//             list.Add(new EventOption(this, SkipBook, "SELF_HELP_BOOK.pages.INITIAL.options.NO_OPTIONS"));
//         }
//         return list;
//     }
//     private async Task ReadTheBack()
//     {
//         await SelectAndEnchant<Sharp>(2, CardType.Attack, L10NLookup("SELF_HELP_BOOK.pages.READ_THE_BACK.description"));
//     }
//     private async Task ReadPassage()
//     {
//         await SelectAndEnchant<Nimble>(2, CardType.Skill, L10NLookup("SELF_HELP_BOOK.pages.READ_PASSAGE.description"));
//     }
//     private async Task ReadEntireBook()
//     {
//         await SelectAndEnchant<Swift>(2, CardType.Power, L10NLookup("SELF_HELP_BOOK.pages.READ_ENTIRE_BOOK.description"));
//     }
//     private bool PlayerHasCardsAvailable<T>(Player player, CardType typeRestriction) where T : EnchantmentModel
//     {
//         EnchantmentModel enchantment = ModelDb.Enchantment<T>();
//         return PileType.Deck.GetPile(player).Cards.FirstOrDefault((CardModel c) => DeckFilter(c, enchantment, typeRestriction)) != null;
//     }
//     private async Task SelectAndEnchant<T>(int amount, CardType typeRestriction, LocString finalDescription) where T : EnchantmentModel
//     {
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1);
//         EnchantmentModel enchantment = ModelDb.Enchantment<T>();
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(Owner, enchantment, amount, (CardModel? c) => c.Type == typeRestriction, prefs)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await ApplyEnchantment<T>(cardModel, amount);
//         }
//         SetEventFinished(finalDescription);
//     }
//     private bool DeckFilter(CardModel card, EnchantmentModel enchantment, CardType type)
//     {
//         if (card.Pile.Type == PileType.Deck && card.Type == type)
//         {
//             return enchantment.CanEnchant(card);
//         }
//         return false;
//     }
//     private Task ApplyEnchantment<T>(CardModel card, int amount) where T : EnchantmentModel
//     {
//         CardCmd.Enchant<T>(card, amount);
//         NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(card);
//         if (nCardEnchantVfx != null)
//         {
//             NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//         }
//         return Task.CompletedTask;
//     }
//     private Task SkipBook()
//     {
//         SetEventFinished(L10NLookup("SELF_HELP_BOOK.pages.NO_OPTIONS.description"));
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SelfHelpBook;

/// `_sharpAmount`
const SHARP_AMOUNT: i32 = 2;
/// `_nimbleAmount`
const NIMBLE_AMOUNT: i32 = 2;
/// `_swiftAmount`
const SWIFT_AMOUNT: i32 = 2;

/// `DeckFilter(card, enchantment, type)`
fn deck_filter(g: &Game, card: CardUid, enchantment: EnchantmentId, ty: CardType) -> bool {
    if g.card(card).pile == PileType::Deck && g.card(card).ty() == ty {
        return CardCmd::can_enchant(g, enchantment, card);
    }
    false
}

/// `PlayerHasCardsAvailable<T>(player, typeRestriction)`
fn player_has_cards_available(g: &Game, p: PlayerId, enchantment: EnchantmentId, type_restriction: CardType) -> bool {
    g.player(p).deck.iter().any(|c| deck_filter(g, *c, enchantment, type_restriction))
}

/// `SelectAndEnchant<T>(amount, typeRestriction, finalDescription)`
fn select_and_enchant(cx: &mut Cx, enchantment: EnchantmentId, amount: i32, type_restriction: CardType, final_description: &str) -> R {
    let me = event::owner(cx.g);
    let filter = |g: &Game, c: CardUid| g.card(c).ty() == type_restriction;
    let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, enchantment, Some(&filter), Prefs::enchant(1))?.first().copied();
    if let Some(c) = card_model {
        // ApplyEnchantment
        CardCmd::enchant(cx.g, enchantment, c, Dec::from_i32(amount));
    }
    event::finish(cx, final_description)
}

impl EventBehavior for SelfHelpBook {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Enchantment1", EnchantmentId::Sharp.title());
        event::set_str_var(cx.g, "Enchantment2", EnchantmentId::Nimble.title());
        event::set_str_var(cx.g, "Enchantment3", EnchantmentId::Swift.title());
        event::set_var(cx.g, "Enchantment1Amount", Dec::from_i32(SHARP_AMOUNT));
        event::set_var(cx.g, "Enchantment2Amount", Dec::from_i32(NIMBLE_AMOUNT));
        event::set_var(cx.g, "Enchantment3Amount", Dec::from_i32(SWIFT_AMOUNT));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let mut list = Vec::new();
        let flag = player_has_cards_available(cx.g, event::owner(cx.g), EnchantmentId::Sharp, CardType::Attack);
        let flag2 = player_has_cards_available(cx.g, event::owner(cx.g), EnchantmentId::Nimble, CardType::Skill);
        let flag3 = player_has_cards_available(cx.g, event::owner(cx.g), EnchantmentId::Swift, CardType::Power);
        if flag | flag2 | flag3 {
            if flag {
                list.push(EventOption::new("SELF_HELP_BOOK.pages.INITIAL.options.READ_THE_BACK"));
            } else {
                list.push(EventOption::locked("SELF_HELP_BOOK.pages.INITIAL.options.READ_THE_BACK_LOCKED"));
            }
            if flag2 {
                list.push(EventOption::new("SELF_HELP_BOOK.pages.INITIAL.options.READ_PASSAGE"));
            } else {
                list.push(EventOption::locked("SELF_HELP_BOOK.pages.INITIAL.options.READ_PASSAGE_LOCKED"));
            }
            if flag3 {
                list.push(EventOption::new("SELF_HELP_BOOK.pages.INITIAL.options.READ_ENTIRE_BOOK"));
            } else {
                list.push(EventOption::locked("SELF_HELP_BOOK.pages.INITIAL.options.READ_ENTIRE_BOOK_LOCKED"));
            }
        } else {
            list.push(EventOption::new("SELF_HELP_BOOK.pages.INITIAL.options.NO_OPTIONS"));
        }
        let pick = event::choose_option(cx, me, "SELF_HELP_BOOK.pages.INITIAL.description", &list)?;
        if list.len() == 1 {
            // SkipBook
            return event::finish(cx, "SELF_HELP_BOOK.pages.NO_OPTIONS.description");
        }
        match pick {
            // ReadTheBack
            0 => select_and_enchant(cx, EnchantmentId::Sharp, SHARP_AMOUNT, CardType::Attack, "SELF_HELP_BOOK.pages.READ_THE_BACK.description"),
            // ReadPassage
            1 => select_and_enchant(cx, EnchantmentId::Nimble, NIMBLE_AMOUNT, CardType::Skill, "SELF_HELP_BOOK.pages.READ_PASSAGE.description"),
            // ReadEntireBook
            _ => select_and_enchant(cx, EnchantmentId::Swift, SWIFT_AMOUNT, CardType::Power, "SELF_HELP_BOOK.pages.READ_ENTIRE_BOOK.description"),
        }
    }
}
