// PORT-STATUS: stub
//! `PandorasBox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PandorasBox.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PandorasBox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     public override async Task AfterObtained()
//     {
//         List<CardModel> source = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c != null && c.IsBasicStrikeOrDefend && c.IsRemovable).ToList();
//         IEnumerable<CardTransformation> transformations = source.Select((CardModel c) => new CardTransformation(c, CardFactory.CreateRandomCardForTransform(c, isInCombat: false, Owner.RunState.Rng.Niche)));
//         List<CardPileAddResult> list = (await CardCmd.Transform(transformations, null, CardPreviewStyle.None)).ToList();
//         if (list.Count > 0 && LocalContext.IsMe(Owner))
//         {
//             NSimpleCardsViewScreen.ShowScreen(list, new LocString("relics", "PANDORAS_BOX.infoText"));
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PandorasBox;

impl Hooks<RelicRef> for PandorasBox {}

impl RelicBehavior for PandorasBox {
    fn ported(&self) -> bool {
        false
    }
}
