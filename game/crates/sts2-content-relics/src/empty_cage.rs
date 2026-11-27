// PORT-STATUS: done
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
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let count = cx.relic_var(RelicId::EmptyCage, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_removal(cx, cx.owner(_me), Prefs::remove(count), None)?;
        for item in list {
            CardPileCmd::remove_from_deck(cx, &[item])?;
        }
        Ok(())
    }
}
