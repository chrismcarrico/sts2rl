// PORT-STATUS: done
//! `TheLegendsWereTrue` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TheLegendsWereTrue.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TheLegendsWereTrue : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(8m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex == 0 && runState.Players.All((Player p) => p.Deck.Cards.Count > 0))
//         {
//             return runState.Players.All((Player p) => p.Creature.CurrentHp >= 10);
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, NabTheMap, "THE_LEGENDS_WERE_TRUE.pages.INITIAL.options.NAB_THE_MAP", HoverTipFactory.FromCardWithCardHoverTips<SpoilsMap>()),
//             new EventOption(this, SlowlyFindAnExit, "THE_LEGENDS_WERE_TRUE.pages.INITIAL.options.SLOWLY_FIND_AN_EXIT").ThatDoesDamage(DynamicVars.Damage.BaseValue)
//         });
//     }
//     private async Task NabTheMap()
//     {
//         CardModel card = Owner.RunState.CreateCard<SpoilsMap>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck));
//         await Cmd.CustomScaledWait(0.5f, 1.2f);
//         SetEventFinished(L10NLookup("THE_LEGENDS_WERE_TRUE.pages.NAB_THE_MAP.description"));
//     }
//     private async Task SlowlyFindAnExit()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//         IEnumerable<PotionModel> items = Owner.Character.PotionPool.GetUnlockedPotions(Owner.UnlockState).Concat(ModelDb.PotionPool<SharedPotionPool>().GetUnlockedPotions(Owner.UnlockState));
//         PotionModel potionModel = Owner.PlayerRng.Rewards.NextItem(items);
//         if (potionModel != null)
//         {
//             await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//             {
//                 new PotionReward(potionModel.ToMutable(), Owner)
//             });
//         }
//         SetEventFinished(L10NLookup("THE_LEGENDS_WERE_TRUE.pages.SLOWLY_FIND_AN_EXIT.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct TheLegendsWereTrue;

impl EventBehavior for TheLegendsWereTrue {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Damage", dec!(8));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index == 0 && !g.players[0].deck.is_empty() {
            return g.creature(CreatureId::PLAYER).hp >= 10;
        }
        false
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [
            EventOption::new("THE_LEGENDS_WERE_TRUE.pages.INITIAL.options.NAB_THE_MAP"),
            EventOption::new("THE_LEGENDS_WERE_TRUE.pages.INITIAL.options.SLOWLY_FIND_AN_EXIT"),
        ];
        match event::choose_option(cx, PlayerId::SOLO, "THE_LEGENDS_WERE_TRUE.pages.INITIAL.description", &options)? {
            0 => {
                // NabTheMap
                let card = run::create_card(cx.g, PlayerId::SOLO, CardId::SpoilsMap);
                CardPileCmd::add_to(cx, card, PileType::Deck)?;
                event::finish(cx, "THE_LEGENDS_WERE_TRUE.pages.NAB_THE_MAP.description")
            }
            _ => {
                // SlowlyFindAnExit
                let damage = event::var(cx.g, "Damage");
                hp_loss(cx, damage)?;
                let items = relic_bag::potion_options(cx.g, PlayerId::SOLO, &[]);
                let potion_model = cx.player_rng(PlayerId::SOLO, PStream::Rewards).next_item(&items);
                if let Some(p) = potion_model {
                    rewards::offer_custom(cx, PlayerId::SOLO, vec![Reward::potion(p)])?;
                }
                event::finish(cx, "THE_LEGENDS_WERE_TRUE.pages.SLOWLY_FIND_AN_EXIT.description")
            }
        }
    }
}
