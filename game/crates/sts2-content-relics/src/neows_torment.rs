// PORT-STATUS: done
//! `NeowsTorment` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NeowsTorment.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NeowsTorment : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<NeowsFury>();
//     public override bool HasUponPickupEffect => true;
//     public override async Task AfterObtained()
//     {
//         CardModel card = Owner.RunState.CreateCard<NeowsFury>(Owner);
//         CardCmd.PreviewCardPileAdd(new _003C_003Ez__ReadOnlySingleElementList<CardPileAddResult>(await CardPileCmd.Add(card, PileType.Deck)), 2f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NeowsTorment;

impl Hooks<RelicRef> for NeowsTorment {}

impl RelicBehavior for NeowsTorment {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let card = run::create_card(cx.g, cx.owner(_me), CardId::NeowsFury);
        CardPileCmd::add_to(cx, card, PileType::Deck)?;
        Ok(())
    }
}
