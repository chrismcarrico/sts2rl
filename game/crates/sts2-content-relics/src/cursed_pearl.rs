// PORT-STATUS: stub
//! `CursedPearl` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CursedPearl.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CursedPearl : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Greed>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(333));
//     public override async Task AfterObtained()
//     {
//         await CardPileCmd.AddCurseToDeck<Greed>(Owner);
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CursedPearl;

impl Hooks<RelicRef> for CursedPearl {}

impl RelicBehavior for CursedPearl {
    fn ported(&self) -> bool {
        false
    }
}
