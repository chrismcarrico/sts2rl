// PORT-STATUS: stub
//! `LeafyPoultice` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LeafyPoultice.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LeafyPoultice : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(12m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.MaxHp.BaseValue, isFromCard: false);
//         List<CardModel> source = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.Rarity == CardRarity.Basic).ToList();
//         CardModel cardModel = source.FirstOrDefault((CardModel c) => c.Tags.Contains(CardTag.Strike));
//         CardModel cardModel2 = source.FirstOrDefault((CardModel c) => c.Tags.Contains(CardTag.Defend));
//         List<CardTransformation> list = new List<CardTransformation>();
//         if (cardModel != null)
//         {
//             list.Add(new CardTransformation(cardModel));
//         }
//         if (cardModel2 != null)
//         {
//             list.Add(new CardTransformation(cardModel2));
//         }
//         await CardCmd.Transform(list, Owner.PlayerRng.Transformations);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LeafyPoultice;

impl Hooks<RelicRef> for LeafyPoultice {}

impl RelicBehavior for LeafyPoultice {
    fn ported(&self) -> bool {
        false
    }
}
