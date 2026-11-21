// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for MrStruggles {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner)`
        if player != cx.owner(_me) {
            return Ok(());
        }
        let targets = cx.hittable_enemies();
        let amount = Dec::from_i32(cx.combat().turn_number);
        CreatureCmd::damage(cx, &targets, amount, ValueProp::UNPOWERED, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}}

impl RelicBehavior for MrStruggles {}
