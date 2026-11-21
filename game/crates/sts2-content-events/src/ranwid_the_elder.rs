// PORT-STATUS: done
//! `RanwidTheElder` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/RanwidTheElder.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class RanwidTheElder : EventModel
// {
//     private const string _potionChoiceKey = "RANWID_THE_ELDER.pages.INITIAL.options.POTION";
//     private const string _potionKey = "Potion";
//     private const string _relicChoiceKey = "RANWID_THE_ELDER.pages.INITIAL.options.RELIC";
//     private const string _relicKey = "Relic";
//     private LocString PotionChoiceTitle => new LocString("events", "RANWID_THE_ELDER.pages.INITIAL.options.POTION.title");
//     private LocString PotionChoiceDescription => new LocString("events", "RANWID_THE_ELDER.pages.INITIAL.options.POTION.description");
//     private LocString RelicChoiceTitle => new LocString("events", "RANWID_THE_ELDER.pages.INITIAL.options.RELIC.title");
//     private LocString RelicChoiceDescription => new LocString("events", "RANWID_THE_ELDER.pages.INITIAL.options.RELIC.description");
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new GoldVar(100),
//         new StringVar("Potion", "Potion"),
//         new StringVar("Relic", "Relic")
//     });
//     protected override Task BeforeEventStarted(bool isPreFinished)
//     {
//         Owner.CanRemovePotions = false;
//         return Task.CompletedTask;
//     }
//     protected override void OnEventFinished()
//     {
//         Owner.CanRemovePotions = true;
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex == 0)
//         {
//             return false;
//         }
//         if (runState.Players.Any((Player p) => !GetValidRelics(p).Any()))
//         {
//             return false;
//         }
//         if (runState.Players.Any((Player p) => p.Gold < 100))
//         {
//             return false;
//         }
//         if (runState.Players.Any((Player p) => !p.Potions.Any()))
//         {
//             return false;
//         }
//         return true;
//     }
//     private IEnumerable<RelicModel> GetValidRelics(Player player)
//     {
//         return player.Relics.Where((RelicModel r) => r.IsTradable);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         PotionModel potion = Rng.NextItem(Owner.Potions);
//         if (potion != null)
//         {
//             ((StringVar)DynamicVars["Potion"]).StringValue = potion.Title.GetFormattedText();
//             list.Add(new EventOption(this, async () =>
//             {
//                 await GivePotion(potion);
//             }, PotionChoiceTitle, PotionChoiceDescription, "RANWID_THE_ELDER.pages.INITIAL.options.POTION", potion.HoverTips).ThatHasDynamicTitle());
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "RANWID_THE_ELDER.pages.INITIAL.options.POTION_LOCKED"));
//         }
//         list.Add(new EventOption(this, GiveGold, "RANWID_THE_ELDER.pages.INITIAL.options.GOLD"));
//         RelicModel relic = Rng.NextItem(Owner.Relics.Where((RelicModel r) => r.IsTradable));
//         if (relic != null)
//         {
//             ((StringVar)DynamicVars["Relic"]).StringValue = relic.Title.GetFormattedText();
//             list.Add(new EventOption(this, async () =>
//             {
//                 await GiveRelic(relic);
//             }, RelicChoiceTitle, RelicChoiceDescription, "RANWID_THE_ELDER.pages.INITIAL.options.RELIC", relic.HoverTips).ThatHasDynamicTitle());
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "RANWID_THE_ELDER.pages.INITIAL.options.RELIC_LOCKED"));
//         }
//         return list;
//     }
//     private async Task GivePotion(PotionModel potion)
//     {
//         await PotionCmd.Discard(potion);
//         RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//         await RelicCmd.Obtain(relic, Owner);
//         SetEventFinished(L10NLookup("RANWID_THE_ELDER.pages.POTION.description"));
//     }
//     private async Task GiveGold()
//     {
//         await PlayerCmd.LoseGold(DynamicVars.Gold.IntValue, Owner, GoldLossType.Spent);
//         RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//         await RelicCmd.Obtain(relic, Owner);
//         SetEventFinished(L10NLookup("RANWID_THE_ELDER.pages.GOLD.description"));
//     }
//     private async Task GiveRelic(RelicModel relic)
//     {
//         await RelicCmd.Remove(relic);
//         for (int i = 0; i < 2; i++)
//         {
//             await RelicCmd.Obtain(RelicFactory.PullNextRelicFromFront(Owner).ToMutable(), Owner);
//         }
//         SetEventFinished(L10NLookup("RANWID_THE_ELDER.pages.RELIC.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::{potions, valid_relics};

pub struct RanwidTheElder;

impl EventBehavior for RanwidTheElder {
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
        event::set_var(cx.g, "Gold", dec!(100));
        event::set_str_var(cx.g, "Potion", "Potion");
        event::set_str_var(cx.g, "Relic", "Relic");
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index == 0 {
            return false;
        }
        // MP: `runState.Players.Any(p => !GetValidRelics(p).Any())`
        if g.player_ids().any(|p| valid_relics(g, p).is_empty()) {
            return false;
        }
        // MP: `runState.Players.Any(p => p.Gold < 100)`
        if g.player_ids().any(|p| g.player(p).gold < 100) {
            return false;
        }
        // MP: `runState.Players.Any(p => !p.Potions.Any())`
        if g.player_ids().any(|p| potions(g, p).is_empty()) {
            return false;
        }
        true
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let mut list = Vec::new();
        let owned = potions(cx.g, event::owner(cx.g));
        let potion = event::with_rng(cx, |r| r.next_item(&owned));
        if let Some((_, id)) = potion {
            event::set_str_var(cx.g, "Potion", id.title());
            list.push(EventOption::new("RANWID_THE_ELDER.pages.INITIAL.options.POTION"));
        } else {
            list.push(EventOption::locked("RANWID_THE_ELDER.pages.INITIAL.options.POTION_LOCKED"));
        }
        list.push(EventOption::new("RANWID_THE_ELDER.pages.INITIAL.options.GOLD"));
        let tradable = valid_relics(cx.g, event::owner(cx.g));
        let relic = event::with_rng(cx, |r| r.next_item(&tradable));
        if let Some((_, id)) = relic {
            event::set_str_var(cx.g, "Relic", id.title());
            list.push(EventOption::new("RANWID_THE_ELDER.pages.INITIAL.options.RELIC").with_relic(id));
        } else {
            list.push(EventOption::locked("RANWID_THE_ELDER.pages.INITIAL.options.RELIC_LOCKED"));
        }
        match event::choose_option(cx, me, "RANWID_THE_ELDER.pages.INITIAL.description", &list)? {
            0 => {
                // GivePotion
                let (slot, _) = potion.expect("potion option was not locked");
                PotionCmd::discard(cx, me, slot)?;
                let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
                RelicCmd::obtain(cx, me, relic)?;
                event::finish(cx, "RANWID_THE_ELDER.pages.POTION.description")
            }
            1 => {
                // GiveGold
                let gold = event::var_int(cx.g, "Gold");
                PlayerCmd::lose_gold(cx, me, Dec::from_i32(gold))?;
                let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
                RelicCmd::obtain(cx, me, relic)?;
                event::finish(cx, "RANWID_THE_ELDER.pages.GOLD.description")
            }
            _ => {
                // GiveRelic
                let (relic, _) = relic.expect("relic option was not locked");
                RelicCmd::remove(cx, relic)?;
                for _ in 0..2 {
                    let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
                    RelicCmd::obtain(cx, me, relic)?;
                }
                event::finish(cx, "RANWID_THE_ELDER.pages.RELIC.description")
            }
        }
    }
}
