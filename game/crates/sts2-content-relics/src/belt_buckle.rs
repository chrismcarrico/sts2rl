// PORT-STATUS: stub
//! `BeltBuckle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BeltBuckle.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCombatEnd, AfterPotionProcured, AfterPotionDiscarded, AfterPotionUsed, AfterCombatVictory
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BeltBuckle : RelicModel
// {
//     private bool _dexterityApplied;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     private bool DexterityApplied
//     {
//         get
//         {
//             return _dexterityApplied;
//         }
//         set
//         {
//             AssertMutable();
//             _dexterityApplied = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>());
//     public override async Task AfterObtained()
//     {
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override async Task BeforeCombatStart()
//     {
//         DexterityApplied = false;
//         RefreshStatus();
//         if (!Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         RefreshStatus();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterPotionProcured(PotionModel potion)
//     {
//         RefreshStatus();
//         if (CombatManager.Instance.IsInProgress && Owner.Potions.Any())
//         {
//             await RemoveDexterity();
//         }
//     }
//     public override async Task AfterPotionDiscarded(PotionModel potion)
//     {
//         RefreshStatus();
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override async Task AfterPotionUsed(PotionModel potion, Creature? target)
//     {
//         RefreshStatus();
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override Task AfterCombatVictory(CombatRoom room)
//     {
//         DexterityApplied = false;
//         RefreshStatus();
//         return Task.CompletedTask;
//     }
//     private async Task ApplyDexterity()
//     {
//         if (!DexterityApplied)
//         {
//             DexterityApplied = true;
//             Flash();
//             await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Dexterity.BaseValue, null, null);
//         }
//     }
//     private async Task RemoveDexterity()
//     {
//         if (DexterityApplied)
//         {
//             DexterityApplied = false;
//             Flash();
//             await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, -DynamicVars.Dexterity.BaseValue, null, null);
//         }
//     }
//     private void RefreshStatus()
//     {
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             Status = RelicStatus.Active;
//         }
//         else
//         {
//             Status = RelicStatus.Normal;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeltBuckle;

impl Hooks<RelicRef> for BeltBuckle {}

impl RelicBehavior for BeltBuckle {
    fn ported(&self) -> bool {
        false
    }
}
