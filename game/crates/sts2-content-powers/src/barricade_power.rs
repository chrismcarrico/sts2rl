// PORT-STATUS: done
//! `BarricadePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BarricadePower.cs`
//
// Hooks overridden in C#: ShouldClearBlock
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BarricadePower : PowerModel
// {
//     private const string _applierNameKey = "ApplierName";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("ApplierName"));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         Creature applier2 = Applier;
//         if (applier2 != null && applier2.IsMonster)
//         {
//             ((StringVar)DynamicVars["ApplierName"]).StringValue = Applier.Monster.Title.GetFormattedText();
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldClearBlock(Creature creature)
//     {
//         if (Owner != creature)
//         {
//             return true;
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BarricadePower;

hooks! { impl Hooks<PowerRef> for BarricadePower {
    fn should_clear_block(&self, _g: &Game, me: PowerRef, creature: CreatureId) -> bool {
        if me.owner != creature {
            return true;
        }
        false
    }
}}

// `AfterApplied` only fills the "ApplierName" string var (hover text): presentation, dropped.
impl PowerBehavior for BarricadePower {}
