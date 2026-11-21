// PORT-STATUS: done
//! `SapphireSeed` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SapphireSeed.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SapphireSeed : EventModel
// {
//     private const string _enchantmentKey = "Enchantment";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("Enchantment", ModelDb.Enchantment<Sown>().Title.GetFormattedText()),
//         new HealVar(9m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Eat, "SAPPHIRE_SEED.pages.INITIAL.options.EAT"),
//             new EventOption(this, Plant, "SAPPHIRE_SEED.pages.INITIAL.options.PLANT", HoverTipFactory.FromEnchantment<Sown>())
//         });
//     }
//     private async Task Eat()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.IntValue);
//         CardModel cardModel = (await CardSelectCmd.FromDeckForUpgrade(Owner, new CardSelectorPrefs(CardSelectorPrefs.UpgradeSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Upgrade(cardModel);
//         }
//         SetEventFinished(L10NLookup("SAPPHIRE_SEED.pages.EAT.description"));
//     }
//     private async Task Plant()
//     {
//         EnchantmentModel sown = ModelDb.Enchantment<Sown>();
//         List<CardModel> cards = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => sown.CanEnchant(c)).ToList();
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1), cards: cards, enchantment: sown, amount: 1)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<Sown>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("SAPPHIRE_SEED.pages.PLANT.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SapphireSeed;

impl EventBehavior for SapphireSeed {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Enchantment", EnchantmentId::Sown.title());
        event::set_var(cx.g, "Heal", dec!(9));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [EventOption::new("SAPPHIRE_SEED.pages.INITIAL.options.EAT"), EventOption::new("SAPPHIRE_SEED.pages.INITIAL.options.PLANT")];
        match event::choose_option(cx, PlayerId::SOLO, "SAPPHIRE_SEED.pages.INITIAL.description", &options)? {
            0 => {
                // Eat
                let heal = event::var_int(cx.g, "Heal");
                CreatureCmd::heal(cx, cx.player_creature(), Dec::from_i32(heal))?;
                let card_model = CardSelectCmd::from_deck_for_upgrade(cx, PlayerId::SOLO, Prefs::upgrade(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::upgrade(cx.g, c);
                }
                event::finish(cx, "SAPPHIRE_SEED.pages.EAT.description")
            }
            _ => {
                // Plant
                let cards: Vec<CardUid> = cx.players[0].deck.iter().copied().filter(|c| CardCmd::can_enchant(cx.g, EnchantmentId::Sown, *c)).collect();
                let card_model = CardSelectCmd::from_deck_for_enchantment_cards(cx, PlayerId::SOLO, &cards, EnchantmentId::Sown, Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::Sown, c, dec!(1));
                }
                event::finish(cx, "SAPPHIRE_SEED.pages.PLANT.description")
            }
        }
    }
}
