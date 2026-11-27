// PORT-STATUS: done
//! `GraveOfTheForgotten` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/GraveOfTheForgotten.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class GraveOfTheForgotten : EventModel
// {
//     private const string _enchantmentKey = "Enchantment";
//     private const string _relicKey = "Relic";
//     private const string _curseKey = "Curse";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new StringVar("Relic", ModelDb.Relic<ForgottenSoul>().Title.GetFormattedText()),
//         new StringVar("Enchantment", ModelDb.Enchantment<SoulsPower>().Title.GetFormattedText()),
//         new StringVar("Curse", ModelDb.Card<Decay>().Title)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All(HasEnchantableCards);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         EventOption eventOption = ((!HasEnchantableCards(Owner)) ? new EventOption(this, null, "GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.CONFRONT_LOCKED") : new EventOption(this, Confront, "GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.CONFRONT", HoverTipFactory.FromEnchantment<SoulsPower>().Concat(HoverTipFactory.FromCardWithCardHoverTips<Decay>())));
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             eventOption,
//             new EventOption(this, Accept, "GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.ACCEPT", HoverTipFactory.FromRelic<ForgottenSoul>())
//         });
//     }
//     private async Task Confront()
//     {
//         await CardPileCmd.AddCurseToDeck<Decay>(Owner);
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(Owner, ModelDb.Enchantment<SoulsPower>(), 1, new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<SoulsPower>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("GRAVE_OF_THE_FORGOTTEN.pages.CONFRONT.description"));
//     }
//     private async Task Accept()
//     {
//         await RelicCmd.Obtain<ForgottenSoul>(Owner);
//         SetEventFinished(L10NLookup("GRAVE_OF_THE_FORGOTTEN.pages.ACCEPT.description"));
//     }
//     private bool HasEnchantableCards(Player player)
//     {
//         IReadOnlyList<CardModel> cards = PileType.Deck.GetPile(player).Cards;
//         return cards.Any((CardModel c) => ModelDb.Enchantment<SoulsPower>().CanEnchant(c));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GraveOfTheForgotten;

/// `HasEnchantableCards(player)`
fn has_enchantable_cards(g: &Game, p: PlayerId) -> bool {
    g.player(p).deck.iter().any(|c| CardCmd::can_enchant(g, EnchantmentId::SoulsPower, *c))
}

impl EventBehavior for GraveOfTheForgotten {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Relic", RelicId::ForgottenSoul.title());
        event::set_str_var(cx.g, "Enchantment", EnchantmentId::SoulsPower.title());
        event::set_str_var(cx.g, "Curse", CardId::Decay.title());
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(HasEnchantableCards)`
        g.player_ids().all(|p| has_enchantable_cards(g, p))
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let event_option = if !has_enchantable_cards(cx.g, event::owner(cx.g)) {
            EventOption::locked("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.CONFRONT_LOCKED")
        } else {
            EventOption::new("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.CONFRONT")
        };
        let options = [event_option, EventOption::new("GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.options.ACCEPT")];
        match event::choose_option(cx, me, "GRAVE_OF_THE_FORGOTTEN.pages.INITIAL.description", &options)? {
            0 => {
                // Confront
                CardPileCmd::add_curse_to_deck(cx, me, CardId::Decay)?;
                let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::SoulsPower, None, Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::SoulsPower, c, dec!(1));
                }
                event::finish(cx, "GRAVE_OF_THE_FORGOTTEN.pages.CONFRONT.description")
            }
            _ => {
                // Accept
                RelicCmd::obtain(cx, me, RelicId::ForgottenSoul)?;
                event::finish(cx, "GRAVE_OF_THE_FORGOTTEN.pages.ACCEPT.description")
            }
        }
    }
}
