// PORT-STATUS: stub
//! `IvoryTile` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/IvoryTile.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class IvoryTile : RelicModel
// {
//     private const string _energyThresholdKey = "EnergyThreshold";
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new EnergyVar("EnergyThreshold", 3)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Resources.EnergyValue >= DynamicVars["EnergyThreshold"].IntValue)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IvoryTile;

impl Hooks<RelicRef> for IvoryTile {}

impl RelicBehavior for IvoryTile {
    fn ported(&self) -> bool {
        false
    }
}
