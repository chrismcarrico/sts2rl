// PORT-STATUS: done
//! `RoyalPoison` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RoyalPoison.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RoyalPoison : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(4m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_b::var_props;

pub struct RoyalPoison;

hooks! { impl Hooks<RelicRef> for RoyalPoison {
    fn after_player_turn_start(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)`
        if player == cx.owner(_me) && cx.combat().turn_number <= 1 {
            let amount = cx.relic_var(RelicId::RoyalPoison, Var::Damage);
            CreatureCmd::damage_one(cx, cx.owner_creature(_me), amount, var_props(RelicId::RoyalPoison, Var::Damage), None, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for RoyalPoison {}
