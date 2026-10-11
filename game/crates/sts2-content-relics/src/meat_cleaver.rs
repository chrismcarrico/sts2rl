// PORT-STATUS: stub
//! `MeatCleaver` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MeatCleaver.cs`
//
// Hooks overridden in C#: TryModifyRestSiteOptions
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MeatCleaver : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Cook));
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         options.Add(new CookRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MeatCleaver;

impl Hooks<RelicRef> for MeatCleaver {}

impl RelicBehavior for MeatCleaver {
    fn ported(&self) -> bool {
        false
    }
}
