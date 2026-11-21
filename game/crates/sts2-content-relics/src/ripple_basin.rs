// PORT-STATUS: done
//! `RippleBasin` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RippleBasin.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd, AfterCardPlayed, BeforeSideTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RippleBasin : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(4m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature) && !CombatManager.Instance.History.CardPlaysFinished.Any((CardPlayFinishedEntry e) => e.HappenedThisTurn(Owner.Creature.CombatState) && e.CardPlay.Card.Type == CardType.Attack && e.CardPlay.Card.Owner == Owner))
//         {
//             Flash();
//             Status = RelicStatus.Normal;
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RippleBasin;

// DROPPED(AfterCardPlayed), DROPPED(BeforeSideTurnStart), DROPPED(AfterCombatEnd): Status only.
// MP-OK: AfterCardPlayed's `cardPlay.Card.Owner != Owner` guard only guards that Status change.

hooks! { impl Hooks<RelicRef> for RippleBasin {
    fn before_side_turn_end(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me))
            // MP: `... && e.CardPlay.Card.Owner == Owner`
            && !cx.card_plays_finished().any(|(e, play)| e.happened_this_turn(cx.g) && cx.card(play.card).ty() == CardType::Attack && cx.card(play.card).owner == cx.owner(_me))
        {
            let block = cx.relic_var(RelicId::RippleBasin, Var::Block);
            CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for RippleBasin {}
