// PORT-STATUS: done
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
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        CardPileCmd::add_curse_to_deck(cx, cx.owner(_me), CardId::Greed)?;
        PlayerCmd::gain_gold(cx, cx.owner(_me), cx.relic_var(RelicId::CursedPearl, Var::Gold))
    }
}
