// PORT-STATUS: stub
//! `Storybook` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Storybook.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Storybook : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<BrightestFlame>();
//     public override async Task AfterObtained()
//     {
//         CardModel card = Owner.RunState.CreateCard<BrightestFlame>(Owner);
//         CardCmd.PreviewCardPileAdd(new _003C_003Ez__ReadOnlySingleElementList<CardPileAddResult>(await CardPileCmd.Add(card, PileType.Deck)), 2f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Storybook;

impl Hooks<RelicRef> for Storybook {}

impl RelicBehavior for Storybook {
    fn ported(&self) -> bool {
        false
    }
}
