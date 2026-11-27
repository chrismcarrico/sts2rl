// PORT-STATUS: done
//! `MercuryHourglass` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MercuryHourglass.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MercuryHourglass : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, player.Creature.CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MercuryHourglass;

hooks! { impl Hooks<RelicRef> for MercuryHourglass {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner) { ... }`
        if player != cx.owner(_me) {
            return Ok(());
        }
        // `CreatureCmd.Damage(ctx, targets, DynamicVars.Damage, Owner.Creature)`: the var's value and props (Unpowered).
        let targets = cx.hittable_enemies();
        let damage = cx.relic_var(RelicId::MercuryHourglass, Var::Damage);
        CreatureCmd::damage(cx, &targets, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}}

impl RelicBehavior for MercuryHourglass {}
