// PORT-STATUS: stub
//! `PetrifiedToad` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PetrifiedToad.cs`
//
// Hooks overridden in C#: BeforeCombatStartLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PetrifiedToad : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPotion<PotionShapedRock>());
//     public override async Task BeforeCombatStartLate()
//     {
//         Flash();
//         await PotionCmd.TryToProcure<PotionShapedRock>(Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PetrifiedToad;

impl Hooks<RelicRef> for PetrifiedToad {}

impl RelicBehavior for PetrifiedToad {
    fn ported(&self) -> bool {
        false
    }
}
