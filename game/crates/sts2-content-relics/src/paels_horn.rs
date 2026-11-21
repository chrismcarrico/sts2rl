// PORT-STATUS: done
//! `PaelsHorn` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsHorn.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsHorn : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Relax>();
//     public override async Task AfterObtained()
//     {
//         List<CardPileAddResult> results = new List<CardPileAddResult>();
//         for (int i = 0; i < 2; i++)
//         {
//             CardModel card = Owner.RunState.CreateCard<Relax>(Owner);
//             results.Add(await CardPileCmd.Add(card, PileType.Deck));
//         }
//         CardCmd.PreviewCardPileAdd(results, 2f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsHorn;

impl Hooks<RelicRef> for PaelsHorn {}

impl RelicBehavior for PaelsHorn {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        for _ in 0..2 {
            let card = run::create_card(cx.g, cx.owner(_me), CardId::Relax);
            CardPileCmd::add_to(cx, card, PileType::Deck)?;
        }
        Ok(())
    }
}
