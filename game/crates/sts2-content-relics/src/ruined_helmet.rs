// PORT-STATUS: stub
//! `RuinedHelmet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RuinedHelmet.cs`
//
// Hooks overridden in C#: TryModifyPowerAmountReceived, AfterModifyingPowerAmountReceived, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RuinedHelmet : RelicModel
// {
//     private bool _usedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     private bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override bool TryModifyPowerAmountReceived(PowerModel canonicalPower, Creature target, decimal amount, Creature? applier, out decimal modifiedAmount)
//     {
//         modifiedAmount = amount;
//         if (!(canonicalPower is StrengthPower))
//         {
//             return false;
//         }
//         if (target != Owner.Creature)
//         {
//             return false;
//         }
//         if (amount <= 0m)
//         {
//             return false;
//         }
//         if (UsedThisCombat)
//         {
//             return false;
//         }
//         modifiedAmount *= 2m;
//         return true;
//     }
//     public override Task AfterModifyingPowerAmountReceived(PowerModel power)
//     {
//         Flash();
//         UsedThisCombat = true;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisCombat = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RuinedHelmet;

impl Hooks<RelicRef> for RuinedHelmet {}

impl RelicBehavior for RuinedHelmet {
    fn ported(&self) -> bool {
        false
    }
}
