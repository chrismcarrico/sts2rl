// PORT-STATUS: done
//! `StoneCalendar` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/StoneCalendar.cs`
//
// Hooks overridden in C#: AfterSideTurnStart, BeforeSideTurnEnd, AfterCombatEnd, AfterRoomEntered
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class StoneCalendar : RelicModel
// {
//     private const string _damageTurnKey = "DamageTurn";
//     private bool _isActivating;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool ShowCounter => DisplayAmount > -1;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!CombatManager.Instance.IsInProgress)
//             {
//                 return -1;
//             }
//             if (IsCanonical)
//             {
//                 return -1;
//             }
//             int intValue = DynamicVars["DamageTurn"].IntValue;
//             if (IsActivating)
//             {
//                 return intValue;
//             }
//             int turnNumber = Owner.PlayerCombatState.TurnNumber;
//             if (turnNumber >= intValue)
//             {
//                 return -1;
//             }
//             return turnNumber;
//         }
//     }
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
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(52m, ValueProp.Unpowered),
//         new DynamicVar("DamageTurn", 7m)
//     });
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber == DynamicVars["DamageTurn"].IntValue)
//         {
//             Status = RelicStatus.Active;
//         }
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             int intValue = DynamicVars["DamageTurn"].IntValue;
//             int turnNumber = Owner.PlayerCombatState.TurnNumber;
//             Status = RelicStatus.Normal;
//             if (turnNumber == intValue)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//                 InvokeDisplayAmountChanged();
//             }
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Normal;
//         InvokeDisplayAmountChanged();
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

pub struct StoneCalendar;

// DROPPED: _isActivating / DoActivateVisuals, Status: counter animation only.

hooks! { impl Hooks<RelicRef> for StoneCalendar {
    // DROPPED(AfterSideTurnStart), DROPPED(AfterCombatEnd), DROPPED(AfterRoomEntered): Status / counter refresh only.
    fn before_side_turn_end(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) {
            let int_value = cx.relic_var(RelicId::StoneCalendar, Var::DamageTurn).trunc_i32();
            let turn_number = cx.combat().turn_number;
            if turn_number == int_value {
                let def = RelicId::StoneCalendar.def().vars.iter().find(|v| v.key == Var::Damage).expect("Damage var");
                let targets = cx.hittable_enemies();
                CreatureCmd::damage(cx, &targets, def.base, def.props, Some(cx.owner_creature(_me)), None)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for StoneCalendar {
    fn display_amount(&self, g: &Game, _me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        let int_value = g.relic_var(RelicId::StoneCalendar, Var::DamageTurn).trunc_i32();
        let turn_number = g.combat().turn_number;
        if turn_number >= int_value {
            return None;
        }
        Some(turn_number)
    }
}
