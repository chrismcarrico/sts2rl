// PORT-STATUS: done
//! `Kusarigama` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Kusarigama.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterSideTurnEnd, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Kusarigama : RelicModel
// {
//     private bool _isActivating;
//     private int _attacksPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => CombatManager.Instance.IsInProgress;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return AttacksPlayedThisTurn % DynamicVars.Cards.IntValue;
//             }
//             return DynamicVars.Cards.IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new DamageVar(6m, ValueProp.Unpowered)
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
//     private int AttacksPlayedThisTurn
//     {
//         get
//         {
//             return _attacksPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _attacksPlayedThisTurn = value;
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
//             int intValue = DynamicVars.Cards.IntValue;
//             Status = ((AttacksPlayedThisTurn % intValue == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public override Task BeforeCombatStart()
//     {
//         AttacksPlayedThisTurn = 0;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         AttacksPlayedThisTurn = 0;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner || !CombatManager.Instance.IsInProgress || cardPlay.Card.Type != CardType.Attack)
//         {
//             return;
//         }
//         AttacksPlayedThisTurn++;
//         int intValue = DynamicVars.Cards.IntValue;
//         if (AttacksPlayedThisTurn % intValue == 0)
//         {
//             Creature creature = Owner.RunState.Rng.CombatTargets.NextItem(Owner.Creature.CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.Damage(choiceContext, creature, DynamicVars.Damage, Owner.Creature);
//             }
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         IsActivating = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Kusarigama;

/// `_attacksPlayedThisTurn`
const ATTACKS_PLAYED_THIS_TURN: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.
// DROPPED(AfterCombatEnd): only clears `IsActivating` and the status.

hooks! { impl Hooks<RelicRef> for Kusarigama {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner || ...) return;`
        if cx.card(play.card).owner != cx.owner(me) || !hook::in_progress(cx.g) || cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] += 1;
        let int_value = cx.relic_var(RelicId::Kusarigama, Var::Cards).trunc_i32();
        if cx.relic(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] % int_value == 0 {
            let enemies = cx.hittable_enemies();
            let creature = cx.rng(Stream::CombatTargets).next_item(&enemies);
            if let Some(creature) = creature {
                let damage = cx.relic_var(RelicId::Kusarigama, Var::Damage);
                CreatureCmd::damage_one(cx, creature, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(me)), None)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for Kusarigama {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        Some(g.relic(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] % g.relic_var(RelicId::Kusarigama, Var::Cards).trunc_i32())
    }
}
