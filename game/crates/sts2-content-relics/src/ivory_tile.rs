// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for IvoryTile {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && cardPlay.Resources.EnergyValue >= ...)`
        if cx.card(play.card).owner == cx.owner(me) && play.resources.energy_value >= cx.relic_var(RelicId::IvoryTile, Var::EnergyThreshold).trunc_i32() {
            let energy = cx.relic_var(RelicId::IvoryTile, Var::Energy);
            PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for IvoryTile {}
