// PORT-STATUS: done
//! `FieldOfManSizedHoles` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/FieldOfManSizedHoles.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class FieldOfManSizedHoles : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new GoldVar(75),
//         new CardsVar(2),
//         new StringVar("ResistCurse", ModelDb.Card<Normality>().Title),
//         new StringVar("Enchantment", ModelDb.Enchantment<PerfectFit>().Title.GetFormattedText())
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => CardPile.Get(PileType.Deck, p).Cards.Any(ModelDb.Enchantment<PerfectFit>().CanEnchant));
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Resist, "FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.options.RESIST", HoverTipFactory.FromCardWithCardHoverTips<Normality>()),
//             new EventOption(this, EnterYourHole, "FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.options.ENTER_YOUR_HOLE", HoverTipFactory.FromEnchantment<PerfectFit>())
//         });
//     }
//     private async Task Resist()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//         await CardPileCmd.AddCursesToDeck(new _003C_003Ez__ReadOnlySingleElementList<CardModel>(ModelDb.Card<Normality>()), Owner);
//         SetEventFinished(L10NLookup("FIELD_OF_MAN_SIZED_HOLES.pages.RESIST.description"));
//     }
//     private async Task EnterYourHole()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(Owner, ModelDb.Enchantment<PerfectFit>(), 1, new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<PerfectFit>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("FIELD_OF_MAN_SIZED_HOLES.pages.ENTER_YOUR_HOLE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FieldOfManSizedHoles;

impl EventBehavior for FieldOfManSizedHoles {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Gold", dec!(75));
        event::set_var(cx.g, "Cards", dec!(2));
        event::set_str_var(cx.g, "ResistCurse", CardId::Normality.title());
        event::set_str_var(cx.g, "Enchantment", EnchantmentId::PerfectFit.title());
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => deck.Any(PerfectFit.CanEnchant))`
        g.player_ids().all(|p| g.player(p).deck.iter().any(|c| CardCmd::can_enchant(g, EnchantmentId::PerfectFit, *c)))
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.options.RESIST"),
            EventOption::new("FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.options.ENTER_YOUR_HOLE"),
        ];
        match event::choose_option(cx, me, "FIELD_OF_MAN_SIZED_HOLES.pages.INITIAL.description", &options)? {
            0 => {
                // Resist
                let count = event::var_int(cx.g, "Cards");
                let cards = CardSelectCmd::from_deck_for_removal(cx, me, Prefs::remove(count), None)?;
                CardPileCmd::remove_from_deck(cx, &cards)?;
                CardPileCmd::add_curses_to_deck(cx, me, &[CardId::Normality])?;
                event::finish(cx, "FIELD_OF_MAN_SIZED_HOLES.pages.RESIST.description")
            }
            _ => {
                // EnterYourHole
                let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::PerfectFit, None, Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::PerfectFit, c, dec!(1));
                }
                event::finish(cx, "FIELD_OF_MAN_SIZED_HOLES.pages.ENTER_YOUR_HOLE.description")
            }
        }
    }
}
