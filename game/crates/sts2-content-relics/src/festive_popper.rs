// PORT-STATUS: done
//! `FestivePopper` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FestivePopper.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FestivePopper : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(9m, ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             ICombatState combatState = player.Creature.CombatState;
//             if (Owner.PlayerCombatState.TurnNumber == 1)
//             {
//                 Flash();
//                 VfxCmd.PlayOnCreatureCenters(combatState.HittableEnemies, "vfx/vfx_attack_slash");
//                 await CreatureCmd.Damage(choiceContext, combatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FestivePopper;

hooks! { impl Hooks<RelicRef> for FestivePopper {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner)`
        if player != cx.owner(_me) {
            return Ok(());
        }
        if cx.combat().turn_number == 1 {
            // `CreatureCmd.Damage(ctx, targets, DynamicVars.Damage, Owner.Creature)`: the var's value and props (Unpowered).
            let targets = cx.hittable_enemies();
            let damage = cx.relic_var(RelicId::FestivePopper, Var::Damage);
            CreatureCmd::damage(cx, &targets, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for FestivePopper {}
