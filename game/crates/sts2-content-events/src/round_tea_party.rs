// PORT-STATUS: stub
//! `RoundTeaParty` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/RoundTeaParty.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class RoundTeaParty : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(11m, ValueProp.Unblockable | ValueProp.Unpowered),
//         new StringVar("Relic", ModelDb.Relic<RoyalPoison>().Title.GetFormattedText())
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Creature.CurrentHp >= 12);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, EnjoyTea, "ROUND_TEA_PARTY.pages.INITIAL.options.ENJOY_TEA", HoverTipFactory.FromRelic<RoyalPoison>()),
//             new EventOption(this, PickFight, "ROUND_TEA_PARTY.pages.INITIAL.options.PICK_FIGHT").ThatDoesDamage(DynamicVars.Damage.BaseValue)
//         });
//     }
//     private async Task EnjoyTea()
//     {
//         Creature targetCreature = Owner.Creature;
//         await RelicCmd.Obtain<RoyalPoison>(Owner);
//         await CreatureCmd.Heal(targetCreature, targetCreature.MaxHp - targetCreature.CurrentHp);
//         SetEventFinished(L10NLookup("ROUND_TEA_PARTY.pages.ENJOY_TEA.description"));
//     }
//     private Task PickFight()
//     {
//         SetEventState(L10NLookup("ROUND_TEA_PARTY.pages.PICK_FIGHT.description"), new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, ContinueFight, "ROUND_TEA_PARTY.pages.PICK_FIGHT.options.CONTINUE_FIGHT").ThatWontSaveToChoiceHistory()));
//         return Task.CompletedTask;
//     }
//     private async Task ContinueFight()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//         await RelicCmd.Obtain(RelicFactory.PullNextRelicFromFront(Owner).ToMutable(), Owner);
//         SetEventFinished(L10NLookup("ROUND_TEA_PARTY.pages.CONTINUE_FIGHT.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoundTeaParty;

impl EventBehavior for RoundTeaParty {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
