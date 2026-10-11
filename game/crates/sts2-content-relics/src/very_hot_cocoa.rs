// PORT-STATUS: stub
//! `VeryHotCocoa` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VeryHotCocoa.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VeryHotCocoa : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(4));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VeryHotCocoa;

impl Hooks<RelicRef> for VeryHotCocoa {}

impl RelicBehavior for VeryHotCocoa {
    fn ported(&self) -> bool {
        false
    }
}
