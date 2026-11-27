// PORT-STATUS: done
//! `BeatingRemnant` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BeatingRemnant.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterModifyingHpLostAfterOsty, AfterDamageReceived, BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BeatingRemnant : RelicModel
// {
//     private const string _maxHpLossKey = "MaxHpLoss";
//     private decimal _damageReceivedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     private decimal DamageReceivedThisTurn
//     {
//         get
//         {
//             return _damageReceivedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _damageReceivedThisTurn = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("MaxHpLoss", 20m));
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return amount;
//         }
//         if (target != Owner.Creature)
//         {
//             return amount;
//         }
//         return Math.Min(amount, DynamicVars["MaxHpLoss"].BaseValue - DamageReceivedThisTurn);
//     }
//     public override Task AfterModifyingHpLostAfterOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!CombatManager.Instance.IsInProgress)
//         {
//             return Task.CompletedTask;
//         }
//         if (target != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         DamageReceivedThisTurn += (decimal)result.UnblockedDamage;
//         return Task.CompletedTask;
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         DamageReceivedThisTurn = 0m;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeatingRemnant;

/// `_damageReceivedThisTurn` (a `decimal` in C#, but only ever a sum of integer `UnblockedDamage`s).
const DAMAGE_RECEIVED_THIS_TURN: usize = 0;

hooks! { impl Hooks<RelicRef> for BeatingRemnant {
    fn modify_hp_lost_after_osty(&self, g: &Game, me: RelicRef, target: CreatureId, amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if !hook::in_progress(g) {
            return amount;
        }
        if target != g.owner_creature(me) {
            return amount;
        }
        let received = Dec::from_i32(g.relic(me).unwrap().state[DAMAGE_RECEIVED_THIS_TURN]);
        amount.min(g.relic_var(RelicId::BeatingRemnant, Var::MaxHpLoss) - received)
    }

    // DROPPED(AfterModifyingHpLostAfterOsty): Flash only.

    fn after_damage_received(&self, cx: &mut Cx, me: RelicRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if !hook::in_progress(cx.g) {
            return Ok(());
        }
        if target != cx.owner_creature(me) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[DAMAGE_RECEIVED_THIS_TURN] += result.unblocked_damage;
        Ok(())
    }

    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[DAMAGE_RECEIVED_THIS_TURN] = 0;
        Ok(())
    }
}}

impl RelicBehavior for BeatingRemnant {}
