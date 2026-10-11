// PORT-STATUS: stub
//! `TeaMaster` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TeaMaster.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TeaMaster : EventModel
// {
//     private const string _boneTeaCostKey = "BoneTeaCost";
//     private const string _emberTeaCostKey = "EmberTeaCost";
//     private const int _boneTeaCost = 50;
//     private const int _emberTeaCost = 150;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[5]
//     {
//         new DynamicVar("BoneTeaCost", 50m),
//         new DynamicVar("EmberTeaCost", 150m),
//         new StringVar("BoneTeaDescription", ModelDb.Relic<BoneTea>().DynamicDescription.GetFormattedText()),
//         new StringVar("EmberTeaDescription", ModelDb.Relic<EmberTea>().DynamicDescription.GetFormattedText()),
//         new StringVar("TeaOfDiscourtesyDescription", ModelDb.Relic<TeaOfDiscourtesy>().DynamicDescription.GetFormattedText())
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex < 2)
//         {
//             return runState.Players.All((Player p) => p.Gold >= 150);
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         if ((decimal)Owner.Gold >= DynamicVars["BoneTeaCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, BoneTea, "TEA_MASTER.pages.INITIAL.options.BONE_TEA", HoverTipFactory.FromRelicExcludingItself<BoneTea>()));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "TEA_MASTER.pages.INITIAL.options.BONE_TEA_LOCKED"));
//         }
//         if ((decimal)Owner.Gold >= DynamicVars["EmberTeaCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, EmberTea, "TEA_MASTER.pages.INITIAL.options.EMBER_TEA", HoverTipFactory.FromRelicExcludingItself<EmberTea>()));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "TEA_MASTER.pages.INITIAL.options.EMBER_TEA_LOCKED"));
//         }
//         list.Add(new EventOption(this, TeaOfDiscourtesy, "TEA_MASTER.pages.INITIAL.options.TEA_OF_DISCOURTESY", HoverTipFactory.FromRelicExcludingItself<TeaOfDiscourtesy>()));
//         return list;
//     }
//     private async Task BoneTea()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["BoneTeaCost"].BaseValue, Owner, GoldLossType.Spent);
//         await RelicCmd.Obtain<BoneTea>(Owner);
//         SetEventFinished(L10NLookup("TEA_MASTER.pages.DONE.description"));
//     }
//     private async Task EmberTea()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["EmberTeaCost"].BaseValue, Owner, GoldLossType.Spent);
//         await RelicCmd.Obtain<EmberTea>(Owner);
//         SetEventFinished(L10NLookup("TEA_MASTER.pages.DONE.description"));
//     }
//     private async Task TeaOfDiscourtesy()
//     {
//         await RelicCmd.Obtain<TeaOfDiscourtesy>(Owner);
//         SetEventFinished(L10NLookup("TEA_MASTER.pages.TEA_OF_DISCOURTESY.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TeaMaster;

impl EventBehavior for TeaMaster {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
