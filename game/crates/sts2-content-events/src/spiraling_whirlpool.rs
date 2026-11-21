// PORT-STATUS: done
//! `SpiralingWhirlpool` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SpiralingWhirlpool.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SpiralingWhirlpool : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(0m));
//     public override void CalculateVars()
//     {
//         DynamicVars.Heal.BaseValue = ((Owner != null) ? ((decimal)Owner.Creature.MaxHp * 0.33m) : 0m);
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Deck.Cards.Any(ModelDb.Enchantment<Spiral>().CanEnchant));
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, ObserveTheSpiral, "SPIRALING_WHIRLPOOL.pages.INITIAL.options.OBSERVE", HoverTipFactory.FromEnchantment<Spiral>()),
//             new EventOption(this, Drink, "SPIRALING_WHIRLPOOL.pages.INITIAL.options.DRINK")
//         });
//     }
//     private async Task ObserveTheSpiral()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(Owner, ModelDb.Enchantment<Spiral>(), 1, (CardModel? c) => ModelDb.Enchantment<Spiral>().CanEnchant(c), new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<Spiral>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("SPIRALING_WHIRLPOOL.pages.OBSERVE.description"));
//     }
//     private async Task Drink()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.IntValue);
//         SetEventFinished(L10NLookup("SPIRALING_WHIRLPOOL.pages.DRINK.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpiralingWhirlpool;

impl EventBehavior for SpiralingWhirlpool {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        event::set_var(cx.g, "Heal", dec!(0));
        // CalculateVars
        let max_hp = cx.creature(me.creature()).max_hp;
        event::set_var(cx.g, "Heal", Dec::from_i32(max_hp) * dec!(0.33));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => deck.Any(Spiral.CanEnchant))`
        g.player_ids().all(|p| g.player(p).deck.iter().any(|c| CardCmd::can_enchant(g, EnchantmentId::Spiral, *c)))
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options =
            [EventOption::new("SPIRALING_WHIRLPOOL.pages.INITIAL.options.OBSERVE"), EventOption::new("SPIRALING_WHIRLPOOL.pages.INITIAL.options.DRINK")];
        match event::choose_option(cx, me, "SPIRALING_WHIRLPOOL.pages.INITIAL.description", &options)? {
            0 => {
                // ObserveTheSpiral
                let filter = |g: &Game, c: CardUid| CardCmd::can_enchant(g, EnchantmentId::Spiral, c);
                let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::Spiral, Some(&filter), Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::Spiral, c, dec!(1));
                }
                event::finish(cx, "SPIRALING_WHIRLPOOL.pages.OBSERVE.description")
            }
            _ => {
                // Drink
                let heal = event::var_int(cx.g, "Heal");
                CreatureCmd::heal(cx, me.creature(), Dec::from_i32(heal))?;
                event::finish(cx, "SPIRALING_WHIRLPOOL.pages.DRINK.description")
            }
        }
    }
}
