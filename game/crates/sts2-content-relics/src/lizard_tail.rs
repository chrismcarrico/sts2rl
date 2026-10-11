// PORT-STATUS: stub
//! `LizardTail` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LizardTail.cs`
//
// Hooks overridden in C#: ShouldDieLate, AfterPreventingDeath
// Other overrides: Rarity, IsUsedUp
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LizardTail : RelicModel
// {
//     private bool _wasUsed;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsUsedUp => _wasUsed;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(50m));
//     [SavedProperty]
//     public bool WasUsed
//     {
//         get
//         {
//             return _wasUsed;
//         }
//         set
//         {
//             AssertMutable();
//             _wasUsed = value;
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override bool ShouldDieLate(Creature creature)
//     {
//         if (creature != Owner.Creature)
//         {
//             return true;
//         }
//         if (WasUsed)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterPreventingDeath(Creature creature)
//     {
//         Flash();
//         WasUsed = true;
//         decimal amount = Math.Max(1m, (decimal)creature.MaxHp * (DynamicVars.Heal.BaseValue / 100m));
//         await CreatureCmd.Heal(creature, amount);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LizardTail;

impl Hooks<RelicRef> for LizardTail {}

impl RelicBehavior for LizardTail {
    fn ported(&self) -> bool {
        false
    }
}
