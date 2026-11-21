// PORT-STATUS: done
//! `PlatingPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PlatingPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart, BeforeSideTurnEndEarly, AfterSideTurnStart
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, AfterApplied, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PlatingPower : PowerModel
// {
//     private const string _decrementKey = "Decrement";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Decrement", 1m));
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (Owner.Side == CombatSide.Enemy)
//         {
//             DynamicVars["Decrement"].BaseValue = Owner.CombatState.RunState.Players.Count;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (side != CombatSide.Player)
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.IsPlayer)
//         {
//             return Task.CompletedTask;
//         }
//         if (combatState.RoundNumber > 1)
//         {
//             return Task.CompletedTask;
//         }
//         return CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//     }
//     public override async Task BeforeSideTurnEndEarly(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner) && (Owner.Player == null || Owner.Player.PlayerCombatState.TurnNumber != 1) && (Owner.Side != CombatSide.Enemy || combatState.RoundNumber != 1))
//         {
//             if (Owner.Side == CombatSide.Enemy)
//             {
//                 await PowerCmd.ModifyAmount(new ThrowingPlayerChoiceContext(), this, -DynamicVars["Decrement"].BaseValue, null, null);
//             }
//             else
//             {
//                 await PowerCmd.Decrement(this);
//             }
//         }
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return (decimal)((combatState.Players.Count - 1) * 2 + 1) * amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `Owner.Player` turn number: one turn number per fight.

pub struct PlatingPower;

/// `data` slot of the `Decrement` dynamic var set in AfterApplied (0 = canonical).
const DECREMENT: usize = 0;

hooks! { impl Hooks<PowerRef> for PlatingPower {
    fn before_side_turn_start(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side != CombatSide::Player {
            return Ok(());
        }
        if cx.creature(me.owner).is_player {
            return Ok(());
        }
        if cx.combat().round > 1 {
            return Ok(());
        }
        let amount = cx.power(me).amount;
        CreatureCmd::gain_block(cx, me.owner, Dec::from_i32(amount), ValueProp::UNPOWERED, None)?;
        Ok(())
    }

    fn before_side_turn_end_early(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = cx.power(me).amount;
            CreatureCmd::gain_block(cx, me.owner, Dec::from_i32(amount), ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }

    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let owner = cx.creature(me.owner);
        let (is_player, owner_side) = (owner.is_player, owner.side);
        if participants.contains(&me.owner) && (!is_player || cx.combat().turn_number != 1) && (owner_side != CombatSide::Enemy || cx.combat().round != 1) {
            if owner_side == CombatSide::Enemy {
                // MP: `DynamicVars["Decrement"]`, set to `Players.Count` in AfterApplied (kept in
                // `data[DECREMENT]`; 0 = not set, the canonical value).
                let set = cx.power(me).data[DECREMENT];
                let decrement = if set > 0 { Dec::from_i32(set) } else { cx.power_var(PowerId::PlatingPower, Var::Decrement) };
                PowerCmd::modify_amount(cx, me, -decrement, None, None)?;
            } else {
                PowerCmd::decrement(cx, me)?;
            }
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer`, `AfterApplied` and `GetScaledAmountForMultiplayer` overrides
// (listed in "Other overrides") are ported here.
impl PowerBehavior for PlatingPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // MP: `if (Owner.Side == Enemy) DynamicVars["Decrement"].BaseValue = RunState.Players.Count;`
        // (with one player this is the canonical 1, which `data[DECREMENT] == 0` stands for).
        if cx.creature(me.owner).side == CombatSide::Enemy && cx.is_multiplayer() {
            let n = cx.players.len() as i32;
            cx.power_mut(me).data[DECREMENT] = n;
        }
        Ok(())
    }
    // MP: `ShouldScaleInMultiplayer => true`.
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
    // MP: `((Players.Count - 1) * 2 + 1) * amount`.
    fn scaled_amount_for_multiplayer(&self, g: &Game, _applier: Option<CreatureId>, amount: Dec, _target: CreatureId, _card_source: Option<CardUid>) -> Dec {
        Dec::from_i32((g.players.len() as i32 - 1) * 2 + 1) * amount
    }
}
