// PORT-STATUS: stub
//! `VenerableTeaSet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VenerableTeaSet.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterEnergyReset
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VenerableTeaSet : RelicModel
// {
//     private bool _gainEnergyInNextCombat;
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     [SavedProperty]
//     public bool GainEnergyInNextCombat
//     {
//         get
//         {
//             return _gainEnergyInNextCombat;
//         }
//         set
//         {
//             AssertMutable();
//             if (_gainEnergyInNextCombat != value)
//             {
//                 _gainEnergyInNextCombat = value;
//                 Status = (_gainEnergyInNextCombat ? RelicStatus.Active : RelicStatus.Normal);
//             }
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is RestSiteRoom))
//         {
//             return Task.CompletedTask;
//         }
//         GainEnergyInNextCombat = true;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (Owner == player && GainEnergyInNextCombat)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             GainEnergyInNextCombat = false;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VenerableTeaSet;

impl Hooks<RelicRef> for VenerableTeaSet {}

impl RelicBehavior for VenerableTeaSet {
    fn ported(&self) -> bool {
        false
    }
}
