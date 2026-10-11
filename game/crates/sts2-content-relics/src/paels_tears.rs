// PORT-STATUS: stub
//! `PaelsTears` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsTears.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd, AfterSideTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsTears : RelicModel
// {
//     private bool _hadLeftoverEnergy;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     private bool HadLeftoverEnergy
//     {
//         get
//         {
//             return _hadLeftoverEnergy;
//         }
//         set
//         {
//             AssertMutable();
//             _hadLeftoverEnergy = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         HadLeftoverEnergy = Owner.PlayerCombatState.Energy > 0;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && HadLeftoverEnergy)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         HadLeftoverEnergy = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsTears;

impl Hooks<RelicRef> for PaelsTears {}

impl RelicBehavior for PaelsTears {
    fn ported(&self) -> bool {
        false
    }
}
