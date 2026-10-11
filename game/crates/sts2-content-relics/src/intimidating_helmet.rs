// PORT-STATUS: stub
//! `IntimidatingHelmet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/IntimidatingHelmet.cs`
//
// Hooks overridden in C#: BeforeCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class IntimidatingHelmet : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(4m, ValueProp.Unpowered),
//         new EnergyVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Resources.EnergyValue >= DynamicVars.Energy.IntValue)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IntimidatingHelmet;

impl Hooks<RelicRef> for IntimidatingHelmet {}

impl RelicBehavior for IntimidatingHelmet {
    fn ported(&self) -> bool {
        false
    }
}
