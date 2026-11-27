// PORT-STATUS: done
//! `DollysMirror` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DollysMirror.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DollysMirror : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     public override bool HasUponPickupEffect => true;
//     public override async Task AfterObtained()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckGeneric(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), player: Owner, filter: Filter)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardModel card = Owner.RunState.CloneCard(cardModel);
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck));
//         }
//     }
//     private bool Filter(CardModel c)
//     {
//         return c.Type != CardType.Quest;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DollysMirror;

impl Hooks<RelicRef> for DollysMirror {}

/// `Filter(c)`
fn filter(g: &Game, c: CardUid) -> bool {
    g.card(c).ty() != CardType::Quest
}

impl RelicBehavior for DollysMirror {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let sel = CardSelectCmd::from_deck_generic(cx, cx.owner(_me), Prefs::source(1), Some(&filter), None)?;
        if let Some(&card_model) = sel.first() {
            let card = run::clone_card(cx.g, card_model);
            CardPileCmd::add_to(cx, card, PileType::Deck)?;
        }
        Ok(())
    }
}
