// PORT-STATUS: done
//! `TanxsWhistle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TanxsWhistle.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TanxsWhistle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Whistle>();
//     public override async Task AfterObtained()
//     {
//         CardModel card = Owner.RunState.CreateCard<Whistle>(Owner);
//         CardCmd.PreviewCardPileAdd(new _003C_003Ez__ReadOnlySingleElementList<CardPileAddResult>(await CardPileCmd.Add(card, PileType.Deck)), 2f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TanxsWhistle;

impl Hooks<RelicRef> for TanxsWhistle {}

impl RelicBehavior for TanxsWhistle {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let card = run::create_card(cx.g, cx.owner(_me), CardId::Whistle);
        CardPileCmd::add_to(cx, card, PileType::Deck)?;
        Ok(())
    }
}
