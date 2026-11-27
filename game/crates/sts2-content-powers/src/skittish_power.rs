// PORT-STATUS: done
//! `SkittishPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SkittishPower.cs`
//
// Hooks overridden in C#: AfterAttack, AfterSideTurnEnd
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, InitInternalData, GetScaledAmountForMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SkittishPower : PowerModel
// {
//     private class Data
//     {
//         public bool hasGainedBlockThisTurn;
//     }
//     private const string _extendSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_extend";
//     private const string _retractSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_retract";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public bool HasGainedBlockThisTurn
//     {
//         get
//         {
//             return GetInternalData<Data>().hasGainedBlockThisTurn;
//         }
//         private set
//         {
//             AssertMutable();
//             GetInternalData<Data>().hasGainedBlockThisTurn = value;
//         }
//     }
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (!HasGainedBlockThisTurn && command.DamageProps.HasFlag(ValueProp.Move) && command.ModelSource is CardModel)
//         {
//             DamageResult damageResult = command.Results.SelectMany((List<DamageResult> r) => r).FirstOrDefault((DamageResult r) => r.Receiver == Owner);
//             if (damageResult != null && damageResult.UnblockedDamage != 0)
//             {
//                 HasGainedBlockThisTurn = true;
//                 SfxCmd.Play("event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_retract");
//                 await CreatureCmd.TriggerAnim(Owner, "BlockStart", 0.3f);
//                 await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//             }
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side != Owner.Side)
//         {
//             if (HasGainedBlockThisTurn)
//             {
//                 SfxCmd.Play("event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_extend");
//                 await CreatureCmd.TriggerAnim(Owner, "BlockEnd", 0.15f);
//             }
//             HasGainedBlockThisTurn = false;
//         }
//     }
//     public override decimal GetScaledAmountForMultiplayer(ICombatState combatState, Creature? applier, decimal amount, Creature target, CardModel? cardSource)
//     {
//         return amount * (1m + (decimal)(combatState.Players.Count - 1) * 0.5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SkittishPower;

/// `Data.hasGainedBlockThisTurn`
const HAS_GAINED_BLOCK_THIS_TURN: usize = 0;

hooks! { impl Hooks<PowerRef> for SkittishPower {
    fn after_attack(&self, cx: &mut Cx, me: PowerRef, command: &mut DamageCmd::AttackCommand) -> R {
        if cx.power(me).data[HAS_GAINED_BLOCK_THIS_TURN] == 0 && command.damage_props.contains(ValueProp::MOVE) && matches!(command.model_source, Some(ModelRef::Card(_))) {
            let damage_result = command.all_results().find(|r| r.receiver == me.owner);
            if let Some(r) = damage_result {
                if r.unblocked_damage != 0 {
                    cx.power_mut(me).data[HAS_GAINED_BLOCK_THIS_TURN] = 1;
                    let amount = Dec::from_i32(cx.power(me).amount);
                    CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
                }
            }
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side != cx.creature(me.owner).side {
            cx.power_mut(me).data[HAS_GAINED_BLOCK_THIS_TURN] = 0;
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` and `GetScaledAmountForMultiplayer` overrides (listed in
// "Other overrides") are ported here.
// MP: the `Players.Count` of `GetScaledAmountForMultiplayer` is `g.players.len()`.
impl PowerBehavior for SkittishPower {
    // MP: `ShouldScaleInMultiplayer => true`.
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
    // MP: `amount * (1 + (Players.Count - 1) * 0.5)`.
    fn scaled_amount_for_multiplayer(&self, g: &Game, _applier: Option<CreatureId>, amount: Dec, _target: CreatureId, _card_source: Option<CardUid>) -> Dec {
        let players = Dec::from_i32(g.players.len() as i32);
        amount * (Dec::ONE + (players - Dec::ONE) * dec!(0.5))
    }
}
