// PORT-STATUS: stub
//! `DemonTongue` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DemonTongue.cs`
//
// Hooks overridden in C#: AfterDamageReceived, BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DemonTongue : RelicModel
// {
//     private bool _triggeredThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner.Creature.CombatState != null && Owner.Creature.CombatState.CurrentSide == Owner.Creature.Side && target == Owner.Creature && result.UnblockedDamage > 0 && !_triggeredThisTurn)
//         {
//             _triggeredThisTurn = true;
//             Flash();
//             await CreatureCmd.Heal(Owner.Creature, result.UnblockedDamage);
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         _triggeredThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DemonTongue;

impl Hooks<RelicRef> for DemonTongue {}

impl RelicBehavior for DemonTongue {
    fn ported(&self) -> bool {
        false
    }
}
