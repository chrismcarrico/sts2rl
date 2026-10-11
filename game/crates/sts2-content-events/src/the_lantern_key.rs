// PORT-STATUS: stub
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

impl EventBehavior for TheLanternKey {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
