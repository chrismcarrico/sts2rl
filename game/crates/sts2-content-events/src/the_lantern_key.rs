// PORT-STATUS: done
//! `TheLanternKey` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TheLanternKey.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TheLanternKey : EventModel
// {
//     public override EventLayoutType LayoutType => EventLayoutType.Combat;
//     public override EncounterModel CanonicalEncounter => ModelDb.Encounter<MysteriousKnightEventEncounter>();
//     public override bool IsShared => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(100));
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, ReturnTheKey, "THE_LANTERN_KEY.pages.INITIAL.options.RETURN_THE_KEY"),
//             new EventOption(this, KeepTheKey, "THE_LANTERN_KEY.pages.INITIAL.options.KEEP_THE_KEY")
//         });
//     }
//     private async Task ReturnTheKey()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         SetEventFinished(L10NLookup("THE_LANTERN_KEY.pages.DONE.options.RETURN_THE_KEY.description"));
//     }
//     private Task KeepTheKey()
//     {
//         SetEventState(L10NLookup("THE_LANTERN_KEY.pages.KEEP_THE_KEY.description"), new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, Fight, "THE_LANTERN_KEY.pages.KEEP_THE_KEY.options.FIGHT")));
//         return Task.CompletedTask;
//     }
//     private Task Fight()
//     {
//         List<Reward> list = new List<Reward>();
//         foreach (Player player in Owner.RunState.Players)
//         {
//             list.Add(new SpecialCardReward(player.RunState.CreateCard<LanternKey>(player), player));
//         }
//         EnterCombatWithoutExitingEvent<MysteriousKnightEventEncounter>(list, shouldResumeAfterCombat: false);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheLanternKey;

// `LayoutType` / `CanonicalEncounter`: the combat layout shows `MysteriousKnightEventEncounter` behind the event.

impl EventBehavior for TheLanternKey {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    /// `LayoutType => EventLayoutType.Combat`, `CanonicalEncounter`.
    fn combat_layout_encounter(&self) -> Option<EncounterId> {
        Some(EncounterId::MysteriousKnightEventEncounter)
    }
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Gold", dec!(100));
        Ok(())
    }

    // MP: `IsShared => true`: one event for the party; its logic runs for the owner.
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options =
            [EventOption::new("THE_LANTERN_KEY.pages.INITIAL.options.RETURN_THE_KEY"), EventOption::new("THE_LANTERN_KEY.pages.INITIAL.options.KEEP_THE_KEY")];
        match event::choose_option(cx, me, "THE_LANTERN_KEY.pages.INITIAL.description", &options)? {
            0 => {
                // ReturnTheKey
                let gold = event::var(cx.g, "Gold");
                PlayerCmd::gain_gold(cx, me, gold)?;
                event::finish(cx, "THE_LANTERN_KEY.pages.DONE.options.RETURN_THE_KEY.description")
            }
            _ => {
                // KeepTheKey
                let options = [EventOption::new("THE_LANTERN_KEY.pages.KEEP_THE_KEY.options.FIGHT")];
                event::choose_option(cx, me, "THE_LANTERN_KEY.pages.KEEP_THE_KEY.description", &options)?;
                // Fight
                // MP-APPROX: `foreach (Player player in Owner.RunState.Players) list.Add(new SpecialCardReward(CreateCard<LanternKey>(player), player))`:
                // a `Reward` carries no player and the event combat's extra rewards all go to one player
                // (core request mp-events.md #1), so only the owner's key is added.
                let card = run::create_card(cx.g, me, CardId::LanternKey);
                let list = vec![Reward::SpecialCard { card }];
                event::enter_combat(cx, EncounterId::MysteriousKnightEventEncounter, list, false)
            }
        }
    }
}
