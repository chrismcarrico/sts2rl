// PORT-STATUS: done
//! `Shuriken` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Shuriken.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Shuriken : RelicModel
// {
//     private bool _isActivating;
//     private int _attacksPlayedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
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
//         new PowerVar<StrengthPower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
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
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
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
//         if (cardPlay.Card.Owner == Owner && CombatManager.Instance.IsInProgress && cardPlay.Card.Type == CardType.Attack)
//         {
//             AttacksPlayedThisTurn++;
//             int intValue = DynamicVars.Cards.IntValue;
//             if (AttacksPlayedThisTurn % intValue == 0)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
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
//         AttacksPlayedThisTurn = 0;
//         IsActivating = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Shuriken;

/// `_attacksPlayedThisTurn`
const ATTACKS_PLAYED_THIS_TURN: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.

hooks! { impl Hooks<RelicRef> for Shuriken {
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && ...)`
        if cx.card(play.card).owner == cx.owner(me) && hook::in_progress(cx.g) && cx.card(play.card).ty() == CardType::Attack {
            cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] += 1;
            let int_value = cx.relic_var(RelicId::Shuriken, Var::Cards).trunc_i32();
            if cx.relic(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] % int_value == 0 {
                let owner = cx.owner_creature(me);
                let amount = cx.relic_var(RelicId::Shuriken, Var::StrengthPower);
                PowerCmd::apply(cx, PowerId::StrengthPower, owner, amount, Some(owner), None)?;
            }
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for Shuriken {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        Some(g.relic(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] % g.relic_var(RelicId::Shuriken, Var::Cards).trunc_i32())
    }
}
