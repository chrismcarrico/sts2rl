// PORT-STATUS: stub
//! `MrStruggles` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MrStruggles.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MrStruggles : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             Flash();
//             ICombatState combatState = player.Creature.CombatState;
//             await CreatureCmd.Damage(choiceContext, combatState.HittableEnemies, Owner.PlayerCombatState.TurnNumber, ValueProp.Unpowered, Owner.Creature);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MrStruggles;

impl Hooks<RelicRef> for MrStruggles {}

impl RelicBehavior for MrStruggles {
    fn ported(&self) -> bool {
        false
    }
}
