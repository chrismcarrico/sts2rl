// PORT-STATUS: done
//! `PaperKrane` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaperKrane.cs`
//
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaperKrane : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public decimal ModifyWeakMultiplier(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner.Creature)
//         {
//             return amount;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return amount;
//         }
//         return amount - 0.15m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// No hooks: `ModifyWeakMultiplier` lives in `sts2_core::shared::multipliers::paper_krane_weak`
// and is consulted directly by `WeakPower`.

pub struct PaperKrane;

impl Hooks<RelicRef> for PaperKrane {}

impl RelicBehavior for PaperKrane {}
