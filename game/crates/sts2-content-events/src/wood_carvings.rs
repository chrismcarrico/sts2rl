// PORT-STATUS: done
//! `WoodCarvings` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/WoodCarvings.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class WoodCarvings : EventModel
// {
//     private const string _birdCardKey = "BirdCard";
//     private const string _snakeEnchantmentKey = "SnakeEnchantment";
//     private const string _toricCardKey = "ToricCard";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new StringVar("BirdCard", ModelDb.Card<Peck>().Title),
//         new StringVar("SnakeEnchantment", ModelDb.Enchantment<Slither>().Title.GetFormattedText()),
//         new StringVar("ToricCard", ModelDb.Card<ToricToughness>().Title)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => CardPile.Get(PileType.Deck, p).Cards.Any((CardModel c) => c != null && c.Rarity == CardRarity.Basic && c.IsRemovable));
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         IReadOnlyList<CardModel> cards = PileType.Deck.GetPile(Owner).Cards;
//         EventOption eventOption = ((!cards.Any((CardModel c) => ModelDb.Enchantment<Slither>().CanEnchant(c))) ? new EventOption(this, null, "WOOD_CARVINGS.pages.INITIAL.options.SNAKE_LOCKED") : new EventOption(this, Snake, "WOOD_CARVINGS.pages.INITIAL.options.SNAKE", HoverTipFactory.FromEnchantment<Slither>()));
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//         {
//             new EventOption(this, Bird, "WOOD_CARVINGS.pages.INITIAL.options.BIRD", HoverTipFactory.FromCardWithCardHoverTips<Peck>()),
//             eventOption,
//             new EventOption(this, Torus, "WOOD_CARVINGS.pages.INITIAL.options.TORUS", HoverTipFactory.FromCardWithCardHoverTips<ToricToughness>())
//         });
//     }
//     private async Task Bird()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckGeneric(Owner, new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 1), (CardModel c) => c.IsTransformable && c.Rarity == CardRarity.Basic)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.TransformTo<Peck>(cardModel, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("WOOD_CARVINGS.pages.BIRD.description"));
//     }
//     private async Task Snake()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(Owner, ModelDb.Enchantment<Slither>(), 1, new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<Slither>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("WOOD_CARVINGS.pages.SNAKE.description"));
//     }
//     private async Task Torus()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckGeneric(Owner, new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 1), (CardModel c) => c != null && c.IsTransformable && c.Rarity == CardRarity.Basic)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.TransformTo<ToricToughness>(cardModel, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("WOOD_CARVINGS.pages.TORUS.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct WoodCarvings;

/// The `Bird` / `Torus` filter: `c.IsTransformable && c.Rarity == CardRarity.Basic`.
fn transformable_basic(g: &Game, c: CardUid) -> bool {
    card::is_transformable(g, c) && g.card(c).rarity() == CardRarity::Basic
}

/// `Bird()` / `Torus()`
fn carve(cx: &mut Cx, id: CardId, page: &str) -> R {
    let me = event::owner(cx.g);
    let card_model = CardSelectCmd::from_deck_generic(cx, me, Prefs::transform(1), Some(&transformable_basic), None)?.first().copied();
    if let Some(c) = card_model {
        CardCmd::transform_to(cx, c, id)?;
    }
    event::finish(cx, page)
}

impl EventBehavior for WoodCarvings {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "BirdCard", CardId::Peck.title());
        event::set_str_var(cx.g, "SnakeEnchantment", EnchantmentId::Slither.title());
        event::set_str_var(cx.g, "ToricCard", CardId::ToricToughness.title());
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => deck.Any(c => c.Rarity == Basic && c.IsRemovable))`
        g.player_ids().all(|p| g.player(p).deck.iter().any(|c| g.card(*c).rarity() == CardRarity::Basic && card::is_removable(g, *c)))
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let event_option = if !cx.player(me).deck.iter().any(|c| CardCmd::can_enchant(cx.g, EnchantmentId::Slither, *c)) {
            EventOption::locked("WOOD_CARVINGS.pages.INITIAL.options.SNAKE_LOCKED")
        } else {
            EventOption::new("WOOD_CARVINGS.pages.INITIAL.options.SNAKE")
        };
        let options =
            [EventOption::new("WOOD_CARVINGS.pages.INITIAL.options.BIRD"), event_option, EventOption::new("WOOD_CARVINGS.pages.INITIAL.options.TORUS")];
        match event::choose_option(cx, me, "WOOD_CARVINGS.pages.INITIAL.description", &options)? {
            // Bird
            0 => carve(cx, CardId::Peck, "WOOD_CARVINGS.pages.BIRD.description"),
            1 => {
                // Snake
                let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::Slither, None, Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::Slither, c, dec!(1));
                }
                event::finish(cx, "WOOD_CARVINGS.pages.SNAKE.description")
            }
            // Torus
            _ => carve(cx, CardId::ToricToughness, "WOOD_CARVINGS.pages.TORUS.description"),
        }
    }
}
