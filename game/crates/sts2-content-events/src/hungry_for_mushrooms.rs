// PORT-STATUS: done
//! `HungryForMushrooms` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/HungryForMushrooms.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class HungryForMushrooms : EventModel
// {
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             RelicOption<BigMushroom>(BigMushroom),
//             RelicOption<FragrantMushroom>(FragrantMushroom).ThatDoesDamage(15m)
//         });
//     }
//     private async Task BigMushroom()
//     {
//         await RelicCmd.Obtain<BigMushroom>(Owner);
//         SetEventFinished(L10NLookup("HUNGRY_FOR_MUSHROOMS.pages.BIG_MUSHROOM.description"));
//     }
//     private async Task FragrantMushroom()
//     {
//         await RelicCmd.Obtain<FragrantMushroom>(Owner);
//         SetEventFinished(L10NLookup("HUNGRY_FOR_MUSHROOMS.pages.FRAGRANT_MUSHROOM.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HungryForMushrooms;

impl EventBehavior for HungryForMushrooms {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            event::relic_option(EventId::HungryForMushrooms, RelicId::BigMushroom, "INITIAL"),
            event::relic_option(EventId::HungryForMushrooms, RelicId::FragrantMushroom, "INITIAL"),
        ];
        match event::choose_option(cx, me, "HUNGRY_FOR_MUSHROOMS.pages.INITIAL.description", &options)? {
            0 => {
                // BigMushroom
                RelicCmd::obtain(cx, me, RelicId::BigMushroom)?;
                event::finish(cx, "HUNGRY_FOR_MUSHROOMS.pages.BIG_MUSHROOM.description")
            }
            _ => {
                // FragrantMushroom (the 15 damage shown on the option is the relic's own pickup effect)
                RelicCmd::obtain(cx, me, RelicId::FragrantMushroom)?;
                event::finish(cx, "HUNGRY_FOR_MUSHROOMS.pages.FRAGRANT_MUSHROOM.description")
            }
        }
    }
}
