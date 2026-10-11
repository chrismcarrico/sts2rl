// PORT-STATUS: stub
//! `PreservedFog` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PreservedFog.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PreservedFog : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Folly>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner))
//         {
//             await CardPileCmd.RemoveFromDeck(item);
//         }
//         await CardPileCmd.AddCurseToDeck<Folly>(Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PreservedFog;

impl Hooks<RelicRef> for PreservedFog {}

impl RelicBehavior for PreservedFog {
    fn ported(&self) -> bool {
        false
    }
}
