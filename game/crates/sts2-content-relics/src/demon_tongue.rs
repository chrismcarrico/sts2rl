// PORT-STATUS: done
//! `DemonTongue` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DemonTongue.cs`
//
// Hooks overridden in C#: AfterDamageReceived, BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DemonTongue : RelicModel
// {
//     private bool _triggeredThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner.Creature.CombatState != null && Owner.Creature.CombatState.CurrentSide == Owner.Creature.Side && target == Owner.Creature && result.UnblockedDamage > 0 && !_triggeredThisTurn)
//         {
//             _triggeredThisTurn = true;
//             Flash();
//             await CreatureCmd.Heal(Owner.Creature, result.UnblockedDamage);
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         _triggeredThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DemonTongue;

/// `_triggeredThisTurn`
const TRIGGERED_THIS_TURN: usize = 0;

hooks! { impl Hooks<RelicRef> for DemonTongue {
    fn after_damage_received(&self, cx: &mut Cx, me: RelicRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        let owner = cx.owner_creature(me);
        if cx.in_combat()
            && cx.combat().side == cx.creature(owner).side
            && target == owner
            && result.unblocked_damage > 0
            && cx.relic(me).unwrap().state[TRIGGERED_THIS_TURN] == 0
        {
            cx.relic_mut(me).unwrap().state[TRIGGERED_THIS_TURN] = 1;
            CreatureCmd::heal(cx, owner, Dec::from_i32(result.unblocked_damage))?;
        }
        Ok(())
    }

    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[TRIGGERED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for DemonTongue {}
