// PORT-STATUS: done
//! `PollinousCore` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PollinousCore.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart, AfterCombatEnd, ModifyHandDraw, AfterModifyingHandDraw
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PollinousCore : RelicModel
// {
//     private const string _turnsKey = "Turns";
//     private bool _isActivating;
//     private int _turnsSeen;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return TurnsSeen;
//             }
//             return DynamicVars["Turns"].IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new DynamicVar("Turns", 4m)
//     });
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             UpdateDisplay();
//         }
//     }
//     [SavedProperty]
//     public int TurnsSeen
//     {
//         get
//         {
//             return _turnsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _turnsSeen = value;
//             UpdateDisplay();
//         }
//     }
//     private void UpdateDisplay()
//     {
//         if (IsActivating)
//         {
//             Status = RelicStatus.Normal;
//         }
//         else
//         {
//             int intValue = DynamicVars["Turns"].IntValue;
//             Status = ((TurnsSeen == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         TurnsSeen++;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         if (TurnsSeen != DynamicVars["Turns"].IntValue)
//         {
//             return count;
//         }
//         return count + DynamicVars.Cards.BaseValue;
//     }
//     public override Task AfterModifyingHandDraw()
//     {
//         TurnsSeen = 0;
//         TaskHelper.RunSafely(DoActivateVisuals());
//         return Task.CompletedTask;
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PollinousCore;

/// `TurnsSeen` (`[SavedProperty]`)
const TURNS_SEEN: usize = 0;

// DROPPED(AfterCombatEnd): only resets `Status`.
// DROPPED: `IsActivating` / `DoActivateVisuals` / `UpdateDisplay` (status and counter display only).

hooks! { impl Hooks<RelicRef> for PollinousCore {
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[TURNS_SEEN] += 1;
        Ok(())
    }
    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return count;`
        if player != g.owner(me) {
            return count;
        }
        if g.relic(me).unwrap().state[TURNS_SEEN] != g.relic_var(RelicId::PollinousCore, Var::Turns).trunc_i32() {
            return count;
        }
        count + g.relic_var(RelicId::PollinousCore, Var::Cards)
    }
    fn after_modifying_hand_draw(&self, cx: &mut Cx, me: RelicRef) -> R {
        cx.relic_mut(me).unwrap().state[TURNS_SEEN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for PollinousCore {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[TURNS_SEEN])
    }
}
