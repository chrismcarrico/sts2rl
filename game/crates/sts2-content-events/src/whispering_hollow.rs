// PORT-STATUS: done
//! `WhisperingHollow` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/WhisperingHollow.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class WhisperingHollow : EventModel
// {
//     private const int _baseGold = 35;
//     private const int _goldVariance = 9;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new GoldVar(35),
//         new HpLossVar(9m)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Gold >= 44);
//     }
//     public override void CalculateVars()
//     {
//         DynamicVars.Gold.BaseValue += (decimal)Rng.NextInt(-9, 10);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Gold, "WHISPERING_HOLLOW.pages.INITIAL.options.GOLD"),
//             new EventOption(this, Hug, "WHISPERING_HOLLOW.pages.INITIAL.options.HUG", HoverTipFactory.Static(StaticHoverTip.Transform)).ThatDoesDamage(DynamicVars.HpLoss.IntValue)
//         });
//     }
//     private async Task Gold()
//     {
//         await PlayerCmd.LoseGold(DynamicVars.Gold.IntValue, Owner, GoldLossType.Spent);
//         await RewardsCmd.OfferCustom(Owner, new List<Reward>(2)
//         {
//             new PotionReward(Owner),
//             new PotionReward(Owner)
//         });
//         SetEventFinished(L10NLookup("WHISPERING_HOLLOW.pages.GOLD.description"));
//     }
//     private async Task Hug()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 1), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, Rng, CardPreviewStyle.EventLayout);
//         }
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         SetEventFinished(L10NLookup("WHISPERING_HOLLOW.pages.HUG.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct WhisperingHollow;

/// `_baseGold`
const BASE_GOLD: i32 = 35;
/// `_goldVariance`
const GOLD_VARIANCE: i32 = 9;

impl EventBehavior for WhisperingHollow {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Gold", Dec::from_i32(BASE_GOLD));
        event::set_var(cx.g, "HpLoss", dec!(9));
        // CalculateVars
        let d = event::with_rng(cx, |r| r.next_int_range(-GOLD_VARIANCE, GOLD_VARIANCE + 1));
        let gold = event::var(cx.g, "Gold") + Dec::from_i32(d);
        event::set_var(cx.g, "Gold", gold);
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Gold >= 44)`
        g.player_ids().all(|p| g.player(p).gold >= 44)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [EventOption::new("WHISPERING_HOLLOW.pages.INITIAL.options.GOLD"), EventOption::new("WHISPERING_HOLLOW.pages.INITIAL.options.HUG")];
        match event::choose_option(cx, me, "WHISPERING_HOLLOW.pages.INITIAL.description", &options)? {
            0 => {
                // Gold
                let gold = event::var_int(cx.g, "Gold");
                PlayerCmd::lose_gold(cx, me, Dec::from_i32(gold))?;
                rewards::offer_custom(cx, me, vec![Reward::random_potion(), Reward::random_potion()])?;
                event::finish(cx, "WHISPERING_HOLLOW.pages.GOLD.description")
            }
            _ => {
                // Hug
                let list = CardSelectCmd::from_deck_for_transformation(cx, me, Prefs::transform(1))?;
                for item in list {
                    CardCmd::transform_to_random(cx, item, RngSel::Event)?;
                }
                let loss = event::var(cx.g, "HpLoss");
                hp_loss(cx, loss)?;
                event::finish(cx, "WHISPERING_HOLLOW.pages.HUG.description")
            }
        }
    }
}
