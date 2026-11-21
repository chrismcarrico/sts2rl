// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for PetrifiedToad {
    fn before_combat_start_late(&self, cx: &mut Cx, _me: RelicRef) -> R {
        PotionCmd::try_to_procure(cx, cx.owner(_me), PotionId::PotionShapedRock)?;
        Ok(())
    }
}}

impl RelicBehavior for PetrifiedToad {}
