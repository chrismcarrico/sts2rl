// PORT-STATUS: done
//! `FakeBloodVial` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeBloodVial.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStartLate
// Other overrides: Rarity, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeBloodVial : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(1m));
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

pub struct FakeBloodVial;

hooks! { impl Hooks<RelicRef> for FakeBloodVial {
    fn after_player_turn_start_late(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)`
        if player == cx.owner(_me) && cx.combat().turn_number <= 1 {
            let heal = cx.relic_var(RelicId::FakeBloodVial, Var::Heal).trunc_i32();
            CreatureCmd::heal(cx, cx.owner_creature(_me), Dec::from_i32(heal))?;
        }
        Ok(())
    }
}}

impl RelicBehavior for FakeBloodVial {}
