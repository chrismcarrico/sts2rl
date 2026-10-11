// PORT-STATUS: stub
//! `PrecariousShears` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PrecariousShears.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PrecariousShears : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new DamageVar(16m, ValueProp.Unpowered)
//     });
//     public override async Task AfterObtained()
//     {
//         foreach (CardModel item in await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner))
//         {
//             await CardPileCmd.RemoveFromDeck(item);
//         }
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PrecariousShears;

impl Hooks<RelicRef> for PrecariousShears {}

impl RelicBehavior for PrecariousShears {
    fn ported(&self) -> bool {
        false
    }
}
