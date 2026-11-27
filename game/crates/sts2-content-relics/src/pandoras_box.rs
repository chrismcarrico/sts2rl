// PORT-STATUS: done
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
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `PileType.Deck.GetPile(Owner)`
        // MP-OK: `LocalContext.IsMe(Owner)` only shows the result screen.
        let source: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).is_basic_strike_or_defend() && card::is_removable(cx.g, *c)).collect();
        // LAZY: the `Select` is enumerated by `transformations.ToArray()` at the top of `CardCmd.Transform`,
        // i.e. every replacement is rolled (Niche stream, deck order) before any card leaves the deck.
        let mut transformations: Vec<(CardUid, CardUid)> = Vec::with_capacity(source.len());
        for c in source {
            let replacement = run::with_rng(cx.g, RngSel::Run(Stream::Niche), |g, rng| CardFactory::create_random_card_for_transform(g, c, false, rng));
            transformations.push((c, replacement));
        }
        CardCmd::transform_many(cx, &transformations)?;
        Ok(())
    }
}
