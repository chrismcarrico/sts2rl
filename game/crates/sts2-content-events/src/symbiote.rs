// PORT-STATUS: done
//! `Symbiote` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Symbiote.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class Symbiote : EventModel
// {
//     private const string _enchantmentKey = "Enchantment";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("Enchantment", ModelDb.Enchantment<Corrupted>().Title.GetFormattedText()),
//         new CardsVar(1)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.CurrentActIndex > 0;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         CardPile pile = PileType.Deck.GetPile(Owner);
//         EventOption eventOption = ((!pile.Cards.Any(CanEnchant)) ? new EventOption(this, null, "SYMBIOTE.pages.INITIAL.options.APPROACH_LOCKED") : new EventOption(this, Approach, "SYMBIOTE.pages.INITIAL.options.APPROACH", HoverTipFactory.FromEnchantment<Corrupted>()));
//         EventOption eventOption2 = new EventOption(this, KillWithFire, "SYMBIOTE.pages.INITIAL.options.KILL_WITH_FIRE", HoverTipFactory.Static(StaticHoverTip.Transform));
//         int num = 2;
//         List<EventOption> list = new List<EventOption>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//         int num2 = 0;
//         span[num2] = eventOption;
//         num2++;
//         span[num2] = eventOption2;
//         return list;
//     }
//     private async Task Approach()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1), player: Owner, enchantment: ModelDb.Enchantment<Corrupted>(), amount: 1)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<Corrupted>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("SYMBIOTE.pages.APPROACH.description"));
//     }
//     private async Task KillWithFire()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, Rng, CardPreviewStyle.EventLayout);
//         }
//         SetEventFinished(L10NLookup("SYMBIOTE.pages.KILL_WITH_FIRE.description"));
//     }
//     private static bool CanEnchant(CardModel card)
//     {
//         return ModelDb.Enchantment<Corrupted>().CanEnchant(card);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct Symbiote;

/// `CanEnchant(card)`
fn can_enchant(g: &Game, card: CardUid) -> bool {
    CardCmd::can_enchant(g, EnchantmentId::Corrupted, card)
}

impl EventBehavior for Symbiote {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Enchantment", EnchantmentId::Corrupted.title());
        event::set_var(cx.g, "Cards", dec!(1));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        g.act_index > 0
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let event_option = if !cx.player(me).deck.iter().any(|c| can_enchant(cx.g, *c)) {
            EventOption::locked("SYMBIOTE.pages.INITIAL.options.APPROACH_LOCKED")
        } else {
            EventOption::new("SYMBIOTE.pages.INITIAL.options.APPROACH")
        };
        let event_option2 = EventOption::new("SYMBIOTE.pages.INITIAL.options.KILL_WITH_FIRE");
        let list = [event_option, event_option2];
        match event::choose_option(cx, me, "SYMBIOTE.pages.INITIAL.description", &list)? {
            0 => {
                // Approach
                let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::Corrupted, None, Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::Corrupted, c, dec!(1));
                }
                event::finish(cx, "SYMBIOTE.pages.APPROACH.description")
            }
            _ => {
                // KillWithFire
                let count = event::var_int(cx.g, "Cards");
                let list = CardSelectCmd::from_deck_for_transformation(cx, me, Prefs::transform(count))?;
                for item in list {
                    CardCmd::transform_to_random(cx, item, RngSel::Event)?;
                }
                event::finish(cx, "SYMBIOTE.pages.KILL_WITH_FIRE.description")
            }
        }
    }
}
