// PORT-STATUS: stub
//! `LargeCapsule` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LargeCapsule.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LargeCapsule : RelicModel
// {
//     private const string _relicKey = "Relics";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new IntVar("Relics", 2m));
//     public override async Task AfterObtained()
//     {
//         for (int i = 0; i < DynamicVars["Relics"].IntValue; i++)
//         {
//             RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//             await RelicCmd.Obtain(relic, Owner);
//         }
//         List<CardPileAddResult> list = new List<CardPileAddResult>(2);
//         List<CardPileAddResult> list2 = list;
//         list2.Add(await CardPileCmd.Add(Owner.RunState.CreateCard(GetStrikeForCharacter(Owner.Character), Owner), PileType.Deck));
//         List<CardPileAddResult> list3 = list;
//         list3.Add(await CardPileCmd.Add(Owner.RunState.CreateCard(GetDefendForCharacter(Owner.Character), Owner), PileType.Deck));
//         CardCmd.PreviewCardPileAdd(list, 2f);
//     }
//     private static CardModel GetStrikeForCharacter(CharacterModel character)
//     {
//         if (TestMode.IsOn && character is Deprived)
//         {
//             return ModelDb.Card<StrikeIronclad>();
//         }
//         return character.CardPool.AllCards.First((CardModel c) => c.Rarity == CardRarity.Basic && c.Tags.Contains(CardTag.Strike));
//     }
//     private static CardModel GetDefendForCharacter(CharacterModel character)
//     {
//         if (TestMode.IsOn && character is Deprived)
//         {
//             return ModelDb.Card<DefendIronclad>();
//         }
//         return character.CardPool.AllCards.First((CardModel c) => c.Rarity == CardRarity.Basic && c.Tags.Contains(CardTag.Defend));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LargeCapsule;

impl Hooks<RelicRef> for LargeCapsule {}

impl RelicBehavior for LargeCapsule {
    fn ported(&self) -> bool {
        false
    }
}
