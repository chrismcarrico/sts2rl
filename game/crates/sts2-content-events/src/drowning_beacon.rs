// PORT-STATUS: done
//! `DrowningBeacon` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/DrowningBeacon.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class DrowningBeacon : EventModel
// {
//     private const string _potionKey = "Potion";
//     private const string _relicKey = "Relic";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new HpLossVar(13m),
//         new StringVar("Potion", ModelDb.Potion<GlowwaterPotion>().Title.GetFormattedText()),
//         new StringVar("Relic", ModelDb.Relic<FresnelLens>().Title.GetFormattedText())
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, BottleOption, "DROWNING_BEACON.pages.INITIAL.options.BOTTLE", HoverTipFactory.FromPotion(ModelDb.Potion<GlowwaterPotion>())),
//             new EventOption(this, ClimbOption, "DROWNING_BEACON.pages.INITIAL.options.CLIMB", HoverTipFactory.FromRelic<FresnelLens>()).ThatDecreasesMaxHp(DynamicVars.HpLoss.BaseValue)
//         });
//     }
//     private async Task BottleOption()
//     {
//         await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//         {
//             new PotionReward(ModelDb.Potion<GlowwaterPotion>().ToMutable(), Owner)
//         });
//         SetEventFinished(L10NLookup("DROWNING_BEACON.pages.BOTTLE.description"));
//     }
//     private async Task ClimbOption()
//     {
//         await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.BaseValue, isFromCard: false);
//         await RelicCmd.Obtain(ModelDb.Relic<FresnelLens>().ToMutable(), Owner);
//         SetEventFinished(L10NLookup("DROWNING_BEACON.pages.CLIMB.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DrowningBeacon;

impl EventBehavior for DrowningBeacon {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "HpLoss", dec!(13));
        event::set_str_var(cx.g, "Potion", PotionId::GlowwaterPotion.title());
        event::set_str_var(cx.g, "Relic", RelicId::FresnelLens.title());
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [
            EventOption::new("DROWNING_BEACON.pages.INITIAL.options.BOTTLE"),
            EventOption::new("DROWNING_BEACON.pages.INITIAL.options.CLIMB"),
        ];
        match event::choose_option(cx, PlayerId::SOLO, "DROWNING_BEACON.pages.INITIAL.description", &options)? {
            0 => {
                // BottleOption
                rewards::offer_custom(cx, PlayerId::SOLO, vec![Reward::potion(PotionId::GlowwaterPotion)])?;
                event::finish(cx, "DROWNING_BEACON.pages.BOTTLE.description")
            }
            _ => {
                // ClimbOption
                let hp_loss = event::var(cx.g, "HpLoss");
                CreatureCmd::lose_max_hp(cx, cx.player_creature(), hp_loss, false)?;
                RelicCmd::obtain(cx, PlayerId::SOLO, RelicId::FresnelLens)?;
                event::finish(cx, "DROWNING_BEACON.pages.CLIMB.description")
            }
        }
    }
}
