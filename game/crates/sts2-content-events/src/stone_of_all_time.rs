// PORT-STATUS: done
//! `StoneOfAllTime` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/StoneOfAllTime.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class StoneOfAllTime : EventModel
// {
//     private const string _drinkRandomPotionKey = "DrinkRandomPotion";
//     private const string _drinkMaxHpGain = "DrinkMaxHpGain";
//     private const string _pushHpLoss = "PushHpLoss";
//     private const string _pushVigorousAmountKey = "PushVigorousAmount";
//     private PotionModel? _drinkAndLiftPotion;
//     private PotionModel? DrinkAndLiftPotion
//     {
//         get
//         {
//             return _drinkAndLiftPotion;
//         }
//         set
//         {
//             AssertMutable();
//             _drinkAndLiftPotion = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new StringVar("DrinkRandomPotion"),
//         new DynamicVar("DrinkMaxHpGain", 10m),
//         new DynamicVar("PushHpLoss", 6m),
//         new DynamicVar("PushVigorousAmount", 8m)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex == 1)
//         {
//             return runState.Players.All((Player player) => player.Potions.Any());
//         }
//         return false;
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
//         DrinkAndLiftPotion = Rng.NextItem(Owner.Potions);
//         EventOption eventOption;
//         if (DrinkAndLiftPotion != null)
//         {
//             StringVar stringVar = (StringVar)DynamicVars["DrinkRandomPotion"];
//             stringVar.StringValue = DrinkAndLiftPotion.Title.GetFormattedText();
//             eventOption = new EventOption(this, Lift, "STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT", HoverTipFactory.FromPotion(DrinkAndLiftPotion));
//         }
//         else
//         {
//             eventOption = new EventOption(this, null, "STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT_LOCKED");
//         }
//         EventOption eventOption2 = ((CardPile.Get(PileType.Deck, Owner).Cards.Count((CardModel c) => ModelDb.Enchantment<Vigorous>().CanEnchant(c)) < 1) ? new EventOption(this, null, "STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH_LOCKED") : new EventOption(this, Push, "STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH", HoverTipFactory.FromEnchantment<Vigorous>(DynamicVars["PushVigorousAmount"].IntValue)).ThatDoesDamage(DynamicVars["PushHpLoss"].BaseValue));
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2] { eventOption, eventOption2 });
//     }
//     private async Task Lift()
//     {
//         await PotionCmd.Discard(DrinkAndLiftPotion);
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars["DrinkMaxHpGain"].BaseValue);
//         Rng.NextInt(100);
//         LocString locString = L10NLookup("STONE_OF_ALL_TIME.pages.LIFT.description");
//         locString.Add(DynamicVars["DrinkRandomPotion"]);
//         SetEventFinished(locString);
//     }
//     private async Task Push()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["PushHpLoss"].BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         CardSelectorPrefs prefs = new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1);
//         Vigorous vigorous = ModelDb.Enchantment<Vigorous>();
//         foreach (CardModel item in await CardSelectCmd.FromDeckForEnchantment(Owner, vigorous, DynamicVars["PushVigorousAmount"].IntValue, prefs))
//         {
//             CardCmd.Enchant(vigorous.ToMutable(), item, DynamicVars["PushVigorousAmount"].BaseValue);
//             CardCmd.Preview(item);
//         }
//         Rng.NextInt(100);
//         SetEventFinished(L10NLookup("STONE_OF_ALL_TIME.pages.PUSH.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::{hp_loss, potions};

pub struct StoneOfAllTime;

// `_drinkAndLiftPotion` is a local of `run` (the function replays from the event's start).

impl EventBehavior for StoneOfAllTime {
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

    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "DrinkMaxHpGain", dec!(10));
        event::set_var(cx.g, "PushHpLoss", dec!(6));
        event::set_var(cx.g, "PushVigorousAmount", dec!(8));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index == 1 {
            // MP: `runState.Players.All(player => player.Potions.Any())`
            return g.player_ids().all(|p| !potions(g, p).is_empty());
        }
        false
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let owned = potions(cx.g, event::owner(cx.g));
        let drink_and_lift_potion = event::with_rng(cx, |r| r.next_item(&owned));
        let event_option = if let Some((_, id)) = drink_and_lift_potion {
            event::set_str_var(cx.g, "DrinkRandomPotion", id.title());
            EventOption::new("STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT")
        } else {
            EventOption::locked("STONE_OF_ALL_TIME.pages.INITIAL.options.LIFT_LOCKED")
        };
        let enchantable = cx.player(me).deck.iter().filter(|c| CardCmd::can_enchant(cx.g, EnchantmentId::Vigorous, **c)).count();
        let event_option2 = if enchantable < 1 {
            EventOption::locked("STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH_LOCKED")
        } else {
            EventOption::new("STONE_OF_ALL_TIME.pages.INITIAL.options.PUSH")
        };
        let options = [event_option, event_option2];
        match event::choose_option(cx, me, "STONE_OF_ALL_TIME.pages.INITIAL.description", &options)? {
            0 => {
                // Lift
                let (slot, _) = drink_and_lift_potion.expect("lift option was not locked");
                PotionCmd::discard(cx, me, slot)?;
                let gain = event::var(cx.g, "DrinkMaxHpGain");
                CreatureCmd::gain_max_hp(cx, me.creature(), gain)?;
                // `Rng.NextInt(100)`: the result is unused.
                event::with_rng(cx, |r| r.next_int(100));
                event::finish(cx, "STONE_OF_ALL_TIME.pages.LIFT.description")
            }
            _ => {
                // Push
                let loss = event::var(cx.g, "PushHpLoss");
                hp_loss(cx, loss)?;
                let selected = CardSelectCmd::from_deck_for_enchantment(cx, me, EnchantmentId::Vigorous, None, Prefs::enchant(1))?;
                for item in selected {
                    let amount = event::var(cx.g, "PushVigorousAmount");
                    CardCmd::enchant(cx.g, EnchantmentId::Vigorous, item, amount);
                }
                // `Rng.NextInt(100)`: the result is unused.
                event::with_rng(cx, |r| r.next_int(100));
                event::finish(cx, "STONE_OF_ALL_TIME.pages.PUSH.description")
            }
        }
    }
}
