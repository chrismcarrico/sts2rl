// PORT-STATUS: done
//! `MiniRegent` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MiniRegent.cs`
//
// Hooks overridden in C#: AfterStarsSpent, BeforeSideTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MiniRegent : RelicModel
// {
//     private bool _usedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     private bool UsedThisTurn
//     {
//         get
//         {
//             return _usedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisTurn = value;
//         }
//     }
//     public override async Task AfterStarsSpent(int amount, Player spender)
//     {
//         if (spender == Owner && !UsedThisTurn)
//         {
//             UsedThisTurn = true;
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         UsedThisTurn = false;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `_usedThisTurn`
const USED_THIS_TURN: usize = 0;

pub struct MiniRegent;

hooks! { impl Hooks<RelicRef> for MiniRegent {
    fn after_stars_spent(&self, cx: &mut Cx, me: RelicRef, spender: PlayerId, _amount: i32) -> R {
        // MP: `spender == Owner`
        if spender == cx.owner(me) && cx.relic(me).unwrap().state[USED_THIS_TURN] == 0 {
            cx.relic_mut(me).unwrap().state[USED_THIS_TURN] = 1;
            let amount = cx.relic_var(RelicId::MiniRegent, Var::StrengthPower);
            PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), amount, Some(cx.owner_creature(me)), None)?;
        }
        Ok(())
    }
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[USED_THIS_TURN] = 0;
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for MiniRegent {}
