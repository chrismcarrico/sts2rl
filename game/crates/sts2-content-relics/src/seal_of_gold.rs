// PORT-STATUS: stub
//! `SealOfGold` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SealOfGold.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SealOfGold : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new GoldVar(5)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.Gold >= DynamicVars.Gold.IntValue)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             await PlayerCmd.LoseGold(DynamicVars.Gold.IntValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SealOfGold;

impl Hooks<RelicRef> for SealOfGold {}

impl RelicBehavior for SealOfGold {
    fn ported(&self) -> bool {
        false
    }
}
