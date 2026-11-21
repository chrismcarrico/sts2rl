// PORT-STATUS: done
//! `OrnamentalFan` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/OrnamentalFan.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class OrnamentalFan : RelicModel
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
//         new BlockVar(4m, ValueProp.Unpowered)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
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
//         if (IsActivating || !CombatManager.Instance.IsInProgress)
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
//                 await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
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
//         IsActivating = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OrnamentalFan;

/// `_attacksPlayedThisTurn` (not reset by `AfterCombatEnd` in C#; the next combat's first `BeforeSideTurnStart` clears it)
const ATTACKS_PLAYED_THIS_TURN: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.
// DROPPED(AfterCombatEnd): only clears `IsActivating`.

hooks! { impl Hooks<RelicRef> for OrnamentalFan {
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
            let int_value = cx.relic_var(RelicId::OrnamentalFan, Var::Cards).trunc_i32();
            if cx.relic(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] % int_value == 0 {
                let block = cx.relic_var(RelicId::OrnamentalFan, Var::Block);
                CreatureCmd::gain_block(cx, cx.owner_creature(me), block, ValueProp::UNPOWERED, None)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for OrnamentalFan {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        if !hook::in_progress(g) {
            return None;
        }
        Some(g.relic(me).unwrap().state[ATTACKS_PLAYED_THIS_TURN] % g.relic_var(RelicId::OrnamentalFan, Var::Cards).trunc_i32())
    }
}
