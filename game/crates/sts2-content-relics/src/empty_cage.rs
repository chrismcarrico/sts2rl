// PORT-STATUS: stub
//! `EmptyCage` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/EmptyCage.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class EmptyCage : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner))
//         {
//             await CardPileCmd.RemoveFromDeck(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EmptyCage;

impl Hooks<RelicRef> for EmptyCage {}

impl RelicBehavior for EmptyCage {
    fn ported(&self) -> bool {
        false
    }
}
