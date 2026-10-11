// PORT-STATUS: stub
//! `Astrolabe` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Astrolabe.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Astrolabe : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             CardModel cardModel = CardFactory.CreateRandomCardForTransform(item, isInCombat: false, Owner.RunState.Rng.Niche);
//             CardCmd.Upgrade(cardModel);
//             await CardCmd.Transform(item, cardModel);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Astrolabe;

impl Hooks<RelicRef> for Astrolabe {}

impl RelicBehavior for Astrolabe {
    fn ported(&self) -> bool {
        false
    }
}
