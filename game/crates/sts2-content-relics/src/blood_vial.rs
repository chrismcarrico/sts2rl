// PORT-STATUS: done
//! `BloodVial` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BloodVial.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStartLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BloodVial : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(2m));
//     public override async Task AfterPlayerTurnStartLate(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.IntValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BloodVial;

hooks! { impl Hooks<RelicRef> for BloodVial {
    fn after_player_turn_start_late(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && ...)`
        if player == cx.owner(_me) && cx.combat().turn_number <= 1 {
            let heal = Dec::from_i32(cx.relic_var(RelicId::BloodVial, Var::Heal).trunc_i32());
            CreatureCmd::heal(cx, cx.owner_creature(_me), heal)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for BloodVial {}
