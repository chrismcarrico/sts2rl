// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
