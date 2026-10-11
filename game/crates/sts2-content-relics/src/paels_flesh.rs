// PORT-STATUS: stub
//! `PaelsFlesh` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsFlesh.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, BeforeCombatStart, BeforeSideTurnStart, AfterSideTurnStart, AfterCombatEnd
// Other overrides: Rarity, DisplayAmount, ShowCounter
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsFlesh : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override int DisplayAmount => Owner.PlayerCombatState?.TurnNumber ?? 1;
//     public override bool ShowCounter
//     {
//         get
//         {
//             if (CombatManager.Instance.IsInProgress)
//             {
//                 return Status == RelicStatus.Normal;
//             }
//             return false;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         if (player.PlayerCombatState.TurnNumber < 3)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Energy.BaseValue;
//     }
//     public override Task BeforeCombatStart()
//     {
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber < 3)
//         {
//             return Task.CompletedTask;
//         }
//         if (Status == RelicStatus.Active)
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Active;
//         InvokeDisplayAmountChanged();
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         Status = RelicStatus.Normal;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsFlesh;

impl Hooks<RelicRef> for PaelsFlesh {}

impl RelicBehavior for PaelsFlesh {
    fn ported(&self) -> bool {
        false
    }
}
