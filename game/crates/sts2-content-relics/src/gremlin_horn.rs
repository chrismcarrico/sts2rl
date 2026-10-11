// PORT-STATUS: stub
//! `GremlinHorn` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GremlinHorn.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GremlinHorn : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new CardsVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature target, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (target.Side != Owner.Creature.Side)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GremlinHorn;

impl Hooks<RelicRef> for GremlinHorn {}

impl RelicBehavior for GremlinHorn {
    fn ported(&self) -> bool {
        false
    }
}
