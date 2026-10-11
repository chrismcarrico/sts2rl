// PORT-STATUS: done
//! `PaperPhrog` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaperPhrog.cs`
//
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaperPhrog : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public decimal ModifyVulnerableMultiplier(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner.Creature)
//         {
//             return amount;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return amount;
//         }
//         return amount + 0.25m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaperPhrog;

// No hooks. `ModifyVulnerableMultiplier` is called by `VulnerablePower` and lives in
// `sts2_core::shared::multipliers::paper_phrog_vulnerable`.
impl Hooks<RelicRef> for PaperPhrog {}

impl RelicBehavior for PaperPhrog {}
