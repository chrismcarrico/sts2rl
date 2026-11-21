// PORT-STATUS: done
//! `LetterOpener` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LetterOpener.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterSideTurnStart, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LetterOpener : RelicModel
// {
//     private bool _isActivating;
//     private int _skillsPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => CombatManager.Instance.IsInProgress;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return SkillsPlayedThisTurn % DynamicVars.Cards.IntValue;
//             }
//             return DynamicVars.Cards.IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new DamageVar(5m, ValueProp.Unpowered)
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
//     private int SkillsPlayedThisTurn
//     {
//         get
//         {
//             return _skillsPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _skillsPlayedThisTurn = value;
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
//             Status = ((SkillsPlayedThisTurn % intValue == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public override Task BeforeCombatStart()
//     {
//         SkillsPlayedThisTurn = 0;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             return Task.CompletedTask;
//         }
//         SkillsPlayedThisTurn = 0;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && CombatManager.Instance.IsInProgress && cardPlay.Card.Type == CardType.Skill)
//         {
//             SkillsPlayedThisTurn++;
//             int intValue = DynamicVars.Cards.IntValue;
//             if (SkillsPlayedThisTurn % intValue == 0)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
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
//     public int GetSkillsPlayedForTest()
//     {
//         return SkillsPlayedThisTurn;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LetterOpener;

/// `_skillsPlayedThisTurn`
const SKILLS_PLAYED_THIS_TURN: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.
// DROPPED(AfterCombatEnd): only clears `IsActivating` and the status.
// DROPPED: `GetSkillsPlayedForTest`: test accessor.

hooks! { impl Hooks<RelicRef> for LetterOpener {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        cx.relic_mut(me).unwrap().state[SKILLS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }

    fn after_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        if cx.combat().turn_number == 1 {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[SKILLS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && ...)`
        if cx.card(play.card).owner == cx.owner(me) && hook::in_progress(cx.g) && cx.card(play.card).ty() == CardType::Skill {
            cx.relic_mut(me).unwrap().state[SKILLS_PLAYED_THIS_TURN] += 1;
            let int_value = cx.relic_var(RelicId::LetterOpener, Var::Cards).trunc_i32();
            if cx.relic(me).unwrap().state[SKILLS_PLAYED_THIS_TURN] % int_value == 0 {
                let targets = cx.hittable_enemies();
                let damage = cx.relic_var(RelicId::LetterOpener, Var::Damage);
                CreatureCmd::damage(cx, &targets, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(me)), None)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for LetterOpener {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        Some(g.relic(me).unwrap().state[SKILLS_PLAYED_THIS_TURN] % g.relic_var(RelicId::LetterOpener, Var::Cards).trunc_i32())
    }
}
