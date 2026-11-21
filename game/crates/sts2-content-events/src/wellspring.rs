// PORT-STATUS: done
//! `Wellspring` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Wellspring.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class Wellspring : EventModel
// {
//     private const string _batheKey = "BatheCurses";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("BatheCurses", 1m));
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Bottle, "WELLSPRING.pages.INITIAL.options.BOTTLE"),
//             new EventOption(this, Bathe, "WELLSPRING.pages.INITIAL.options.BATHE", HoverTipFactory.FromCardWithCardHoverTips<Guilty>())
//         });
//     }
//     private async Task Bottle()
//     {
//         IEnumerable<PotionModel> items = Owner.Character.PotionPool.GetUnlockedPotions(Owner.UnlockState).Concat(ModelDb.PotionPool<SharedPotionPool>().GetUnlockedPotions(Owner.UnlockState));
//         PotionModel potionModel = Owner.PlayerRng.Rewards.NextItem(items);
//         if (potionModel != null)
//         {
//             await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//             {
//                 new PotionReward(potionModel.ToMutable(), Owner)
//             });
//         }
//         SetEventFinished(L10NLookup("WELLSPRING.pages.BOTTLE.description"));
//     }
//     private async Task Bathe()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, 1), player: Owner)).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//         await AddGuilty(DynamicVars["BatheCurses"].IntValue);
//         SetEventFinished(L10NLookup("WELLSPRING.pages.BATHE.description"));
//     }
//     private async Task AddGuilty(int amount)
//     {
//         await CardPileCmd.AddCursesToDeck(Enumerable.Repeat(ModelDb.Card<Guilty>(), amount), Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Wellspring;

impl EventBehavior for Wellspring {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "BatheCurses", dec!(1));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [EventOption::new("WELLSPRING.pages.INITIAL.options.BOTTLE"), EventOption::new("WELLSPRING.pages.INITIAL.options.BATHE")];
        match event::choose_option(cx, PlayerId::SOLO, "WELLSPRING.pages.INITIAL.description", &options)? {
            0 => {
                // Bottle
                let items = relic_bag::potion_options(cx.g, PlayerId::SOLO, &[]);
                let potion_model = cx.player_rng(PlayerId::SOLO, PStream::Rewards).next_item(&items);
                if let Some(p) = potion_model {
                    rewards::offer_custom(cx, PlayerId::SOLO, vec![Reward::potion(p)])?;
                }
                event::finish(cx, "WELLSPRING.pages.BOTTLE.description")
            }
            _ => {
                // Bathe
                let cards = CardSelectCmd::from_deck_for_removal(cx, PlayerId::SOLO, Prefs::remove(1), None)?;
                CardPileCmd::remove_from_deck(cx, &cards)?;
                let amount = event::var_int(cx.g, "BatheCurses");
                CardPileCmd::add_curses_to_deck(cx, PlayerId::SOLO, &vec![CardId::Guilty; amount as usize])?;
                event::finish(cx, "WELLSPRING.pages.BATHE.description")
            }
        }
    }
}
