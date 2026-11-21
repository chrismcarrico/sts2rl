// PORT-STATUS: done
//! `PotionCourier` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/PotionCourier.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class PotionCourier : EventModel
// {
//     private const string _foulPotionsKey = "FoulPotions";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("FoulPotions", 3m));
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, GrabPotions, "POTION_COURIER.pages.INITIAL.options.GRAB_POTIONS", HoverTipFactory.FromPotion<FoulPotion>()),
//             new EventOption(this, Ransack, "POTION_COURIER.pages.INITIAL.options.RANSACK")
//         });
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.CurrentActIndex > 0;
//     }
//     private async Task GrabPotions()
//     {
//         List<Reward> list = new List<Reward>();
//         for (int i = 0; i < DynamicVars["FoulPotions"].IntValue; i++)
//         {
//             list.Add(new PotionReward(ModelDb.Potion<FoulPotion>().ToMutable(), Owner));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//         SetEventFinished(L10NLookup("POTION_COURIER.pages.GRAB_POTIONS.description"));
//     }
//     private async Task Ransack()
//     {
//         IEnumerable<PotionModel> items = from p in Owner.Character.PotionPool.GetUnlockedPotions(Owner.UnlockState).Concat(ModelDb.PotionPool<SharedPotionPool>().GetUnlockedPotions(Owner.UnlockState))
//             where p.Rarity == PotionRarity.Uncommon
//             select p;
//         PotionModel potionModel = Owner.PlayerRng.Rewards.NextItem(items);
//         if (potionModel != null)
//         {
//             await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//             {
//                 new PotionReward(potionModel.ToMutable(), Owner)
//             });
//         }
//         SetEventFinished(L10NLookup("POTION_COURIER.pages.RANSACK.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct PotionCourier;

impl EventBehavior for PotionCourier {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "FoulPotions", dec!(3));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        g.act_index > 0
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options =
            [EventOption::new("POTION_COURIER.pages.INITIAL.options.GRAB_POTIONS"), EventOption::new("POTION_COURIER.pages.INITIAL.options.RANSACK")];
        match event::choose_option(cx, PlayerId::SOLO, "POTION_COURIER.pages.INITIAL.description", &options)? {
            0 => {
                // GrabPotions
                let mut list = Vec::new();
                let mut i = 0;
                while i < event::var_int(cx.g, "FoulPotions") {
                    list.push(Reward::potion(PotionId::FoulPotion));
                    i += 1;
                }
                rewards::offer_custom(cx, PlayerId::SOLO, list)?;
                event::finish(cx, "POTION_COURIER.pages.GRAB_POTIONS.description")
            }
            _ => {
                // Ransack
                let items: Vec<PotionId> = relic_bag::potion_options(cx.g, PlayerId::SOLO, &[]).into_iter().filter(|p| p.def().rarity == PotionRarity::Uncommon).collect();
                let potion_model = cx.player_rng(PlayerId::SOLO, PStream::Rewards).next_item(&items);
                if let Some(p) = potion_model {
                    rewards::offer_custom(cx, PlayerId::SOLO, vec![Reward::potion(p)])?;
                }
                event::finish(cx, "POTION_COURIER.pages.RANSACK.description")
            }
        }
    }
}
