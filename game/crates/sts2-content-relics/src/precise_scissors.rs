// PORT-STATUS: done
//! `PreciseScissors` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PreciseScissors.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PreciseScissors : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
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

pub struct PreciseScissors;

impl Hooks<RelicRef> for PreciseScissors {}

impl RelicBehavior for PreciseScissors {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::PreciseScissors, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_removal(cx, cx.owner(_me), Prefs::remove(n), None)?;
        for item in list {
            CardPileCmd::remove_from_deck(cx, &[item])?;
        }
        Ok(())
    }
}
