// PORT-STATUS: stub
//! `ToyBox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ToyBox.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity, HasUponPickupEffect, IsUsedUp, ShowCounter, DisplayAmount, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ToyBox : RelicModel
// {
//     private const string _relicsKey = "Relics";
//     private const string _combatsKey = "Combats";
//     private bool _isActivating;
//     private int _combatsSeen;
//     public static LocString WaxRelicPrefix => new LocString("relics", "TOY_BOX.waxRelicPrefix");
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     public override bool IsUsedUp => CombatsSeen >= DynamicVars["Combats"].IntValue * DynamicVars["Relics"].IntValue;
//     public override bool ShowCounter => !IsUsedUp;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CombatsSeen % DynamicVars["Combats"].IntValue;
//             }
//             return DynamicVars["Combats"].IntValue;
//         }
//     }
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//             InvokeDisplayAmountChanged();
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Relics", 4m),
//         new DynamicVar("Combats", 3m)
//     });
//     public override async Task AfterObtained()
//     {
//         List<Reward> list = new List<Reward>();
//         for (int i = 0; i < DynamicVars["Relics"].IntValue; i++)
//         {
//             RelicModel relicModel = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//             relicModel.IsWax = true;
//             list.Add(new RelicReward(relicModel, Owner));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//     }
//     public override async Task AfterCombatEnd(CombatRoom __)
//     {
//         CombatsSeen++;
//         if (CombatsSeen % DynamicVars["Combats"].IntValue == 0)
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//             RelicModel relicModel = Owner.Relics.FirstOrDefault((RelicModel r) => r != null && r.IsWax && !r.IsMelted);
//             if (relicModel != null)
//             {
//                 await RelicCmd.Melt(relicModel);
//                 await Cmd.CustomScaledWait(0.5f, 0.75f);
//             }
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToyBox;

impl Hooks<RelicRef> for ToyBox {}

impl RelicBehavior for ToyBox {
    fn ported(&self) -> bool {
        false
    }
}
