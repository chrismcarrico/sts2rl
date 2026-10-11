// PORT-STATUS: stub
//! `Pomander` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Pomander.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Pomander : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForUpgrade(prefs: new CardSelectorPrefs(CardSelectorPrefs.UpgradeSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             CardCmd.Upgrade(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pomander;

impl Hooks<RelicRef> for Pomander {}

impl RelicBehavior for Pomander {
    fn ported(&self) -> bool {
        false
    }
}
