// PORT-STATUS: blocked
//! `ByrdonisNest` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/ByrdonisNest.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class ByrdonisNest : EventModel
// {
//     private const string _cardKey = "Card";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new MaxHpVar(7m),
//         new StringVar("Card", ModelDb.Card<ByrdonisEgg>().Title)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Eat, "BYRDONIS_NEST.pages.INITIAL.options.EAT"),
//             new EventOption(this, Take, "BYRDONIS_NEST.pages.INITIAL.options.TAKE", HoverTipFactory.FromCardWithCardHoverTips<ByrdonisEgg>())
//         });
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => !p.HasEventPet());
//     }
//     private async Task Eat()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         SetEventFinished(L10NLookup("BYRDONIS_NEST.pages.EAT.description"));
//     }
//     private async Task Take()
//     {
//         CardModel card = Owner.RunState.CreateCard<ByrdonisEgg>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//         SetEventFinished(L10NLookup("BYRDONIS_NEST.pages.TAKE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_a::has_event_pet;

pub struct ByrdonisNest;

impl EventBehavior for ByrdonisNest {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "MaxHp", dec!(7));
        // `Card` is a StringVar (the egg's title): presentation only.
        Ok(())
    }

    fn ported(&self) -> bool {
        false
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // BLOCKED(core): player-has-event-pet
        // `Player.HasEventPet()` / `RelicModel.AddsPet` are not in the engine; a literal copy lives in
        // `helpers_events_a::has_event_pet` until they are, so the condition is live.
        !has_event_pet(g)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [
            EventOption::new("BYRDONIS_NEST.pages.INITIAL.options.EAT"),
            EventOption::new("BYRDONIS_NEST.pages.INITIAL.options.TAKE"),
        ];
        match event::choose_option(cx, "BYRDONIS_NEST.pages.INITIAL.description", &options)? {
            0 => {
                // Eat
                let max_hp = event::var(cx.g, "MaxHp");
                CreatureCmd::gain_max_hp(cx, cx.player_creature(), max_hp)?;
                event::finish(cx, "BYRDONIS_NEST.pages.EAT.description")
            }
            _ => {
                // Take
                let card = run::create_card(cx.g, CardId::ByrdonisEgg);
                CardPileCmd::add_to(cx, card, PileType::Deck)?;
                event::finish(cx, "BYRDONIS_NEST.pages.TAKE.description")
            }
        }
    }
}
