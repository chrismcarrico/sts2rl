// PORT-STATUS: stub
//! `CrystalSphere` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/CrystalSphere.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class CrystalSphere : EventModel
// {
//     private const string _uncoverFutureCostKey = "UncoverFutureCost";
//     private const string _uncoverFutureProphesizeKey = "UncoverFutureProphesizeCount";
//     private const string _paymentPlanKey = "PaymentPlanCount";
//     private const int _uncoverFutureCost = 50;
//     private const int _uncoverFutureRandomMin = 1;
//     private const int _uncoverFutureRandomMax = 50;
//     private const int _uncoverFutureProphesizeCount = 3;
//     private const int _paymentPlanCount = 6;
//     public override bool IsDeterministic => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DynamicVar("UncoverFutureCost", 50m),
//         new DynamicVar("UncoverFutureProphesizeCount", 3m),
//         new DynamicVar("PaymentPlanCount", 6m),
//         new StringVar("CurseTitle", ModelDb.Card<Debt>().Title)
//     });
//     public override void CalculateVars()
//     {
//         DynamicVars["UncoverFutureCost"].BaseValue += (decimal)Rng.NextInt(1, 50);
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.Players.All((Player p) => p.Gold >= 100))
//         {
//             return runState.CurrentActIndex > 0;
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, UncoverFuture, "CRYSTAL_SPHERE.pages.INITIAL.options.UNCOVER_FUTURE"),
//             new EventOption(this, PaymentPlan, "CRYSTAL_SPHERE.pages.INITIAL.options.PAYMENT_PLAN", HoverTipFactory.FromCardWithCardHoverTips<Debt>())
//         });
//     }
//     private async Task UncoverFuture()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["UncoverFutureCost"].BaseValue, Owner, GoldLossType.Spent);
//         CrystalSphereMinigame crystalSphereMinigame = new CrystalSphereMinigame(Owner, Rng, 3);
//         await crystalSphereMinigame.PlayMinigame();
//         SetEventFinished(L10NLookup("CRYSTAL_SPHERE.pages.FINISH.description"));
//     }
//     private async Task PaymentPlan()
//     {
//         await CardPileCmd.AddCurseToDeck<Debt>(Owner);
//         CrystalSphereMinigame crystalSphereMinigame = new CrystalSphereMinigame(Owner, Rng, 6);
//         await crystalSphereMinigame.PlayMinigame();
//         SetEventFinished(L10NLookup("CRYSTAL_SPHERE.pages.FINISH.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrystalSphere;

impl EventBehavior for CrystalSphere {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
