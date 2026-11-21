// PORT-STATUS: done
//! `WaterloggedScriptorium` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/WaterloggedScriptorium.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class WaterloggedScriptorium : EventModel
// {
//     private const int _spawnGoldRequirement = 55;
//     private const string _pricklySpongeGoldKey = "PricklySpongeGold";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new MaxHpVar(6m),
//         new GoldVar(55),
//         new GoldVar("PricklySpongeGold", 99),
//         new CardsVar(2)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Gold >= 55);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         int num = 1;
//         List<EventOption> list = new List<EventOption>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//         int index = 0;
//         span[index] = new EventOption(this, BloodyInk, "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.BLOODY_INK");
//         List<EventOption> list2 = list;
//         if (Owner.Gold >= DynamicVars.Gold.IntValue)
//         {
//             list2.Add(new EventOption(this, TentacleQuill, "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.TENTACLE_QUILL", HoverTipFactory.FromEnchantment<Steady>()));
//         }
//         else
//         {
//             list2.Add(new EventOption(this, null, "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.TENTACLE_QUILL_LOCKED"));
//         }
//         if (Owner.Gold >= DynamicVars["PricklySpongeGold"].IntValue)
//         {
//             list2.Add(new EventOption(this, PricklySponge, "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.PRICKLY_SPONGE", HoverTipFactory.FromEnchantment<Steady>()));
//         }
//         else
//         {
//             list2.Add(new EventOption(this, null, "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.PRICKLY_SPONGE_LOCKED"));
//         }
//         return list2;
//     }
//     private async Task PricklySponge()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["PricklySpongeGold"].BaseValue, Owner, GoldLossType.Spent);
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, DynamicVars.Cards.IntValue);
//         Steady enchantment = ModelDb.Enchantment<Steady>();
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(Owner, enchantment, 1, prefs))
//         {
//             CardCmd.Enchant<Steady>(item, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(item);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("WATERLOGGED_SCRIPTORIUM.pages.PRICKLY_SPONGE.description"));
//     }
//     private async Task TentacleQuill()
//     {
//         await PlayerCmd.LoseGold(DynamicVars.Gold.BaseValue, Owner, GoldLossType.Spent);
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(prefs: new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1), player: Owner, enchantment: ModelDb.Enchantment<Steady>(), amount: 1)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<Steady>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("WATERLOGGED_SCRIPTORIUM.pages.TENTACLE_QUILL.description"));
//     }
//     private async Task BloodyInk()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         SetEventFinished(L10NLookup("WATERLOGGED_SCRIPTORIUM.pages.BLOODY_INK.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WaterloggedScriptorium;

// `_spawnGoldRequirement` (55) is the literal in `is_allowed`.

impl EventBehavior for WaterloggedScriptorium {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "MaxHp", dec!(6));
        event::set_var(cx.g, "Gold", dec!(55));
        event::set_var(cx.g, "PricklySpongeGold", dec!(99));
        event::set_var(cx.g, "Cards", dec!(2));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Gold >= 55)`
        g.player_ids().all(|p| g.player(p).gold >= 55)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let mut list2 = vec![EventOption::new("WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.BLOODY_INK")];
        if cx.player(me).gold >= event::var_int(cx.g, "Gold") {
            list2.push(EventOption::new("WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.TENTACLE_QUILL"));
        } else {
            list2.push(EventOption::locked("WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.TENTACLE_QUILL_LOCKED"));
        }
        if cx.player(me).gold >= event::var_int(cx.g, "PricklySpongeGold") {
            list2.push(EventOption::new("WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.PRICKLY_SPONGE"));
        } else {
            list2.push(EventOption::locked("WATERLOGGED_SCRIPTORIUM.pages.INITIAL.options.PRICKLY_SPONGE_LOCKED"));
        }
        match event::choose_option(cx, me, "WATERLOGGED_SCRIPTORIUM.pages.INITIAL.description", &list2)? {
            0 => {
                // BloodyInk
                let max_hp = event::var(cx.g, "MaxHp");
                CreatureCmd::gain_max_hp(cx, me.creature(), max_hp)?;
                event::finish(cx, "WATERLOGGED_SCRIPTORIUM.pages.BLOODY_INK.description")
            }
            1 => {
                // TentacleQuill
                let gold = event::var(cx.g, "Gold");
                PlayerCmd::lose_gold(cx, me, gold)?;
                let card_model = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::Steady, None, Prefs::enchant(1))?.first().copied();
                if let Some(c) = card_model {
                    CardCmd::enchant(cx.g, EnchantmentId::Steady, c, dec!(1));
                }
                event::finish(cx, "WATERLOGGED_SCRIPTORIUM.pages.TENTACLE_QUILL.description")
            }
            _ => {
                // PricklySponge
                let gold = event::var(cx.g, "PricklySpongeGold");
                PlayerCmd::lose_gold(cx, me, gold)?;
                let count = event::var_int(cx.g, "Cards");
                let selected = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::Steady, None, Prefs::enchant(count))?;
                for item in selected {
                    CardCmd::enchant(cx.g, EnchantmentId::Steady, item, dec!(1));
                }
                event::finish(cx, "WATERLOGGED_SCRIPTORIUM.pages.PRICKLY_SPONGE.description")
            }
        }
    }
}
