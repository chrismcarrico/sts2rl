// PORT-STATUS: stub
//! `NewLeaf` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NewLeaf.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NewLeaf : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, Owner.RunState.Rng.Niche);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NewLeaf;

impl Hooks<RelicRef> for NewLeaf {}

impl RelicBehavior for NewLeaf {
    fn ported(&self) -> bool {
        false
    }
}
