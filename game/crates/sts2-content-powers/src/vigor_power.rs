// PORT-STATUS: done
//! `VigorPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VigorPower.cs`
//
// Hooks overridden in C#: BeforeAttack, ModifyDamageAdditive, AfterAttack
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VigorPower : PowerModel
// {
//     private class Data
//     {
//         public AttackCommand? commandToModify;
//         public int amountWhenAttackStarted;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeAttack(AttackCommand command)
//     {
//         if (command.Attacker != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!command.DamageProps.IsPoweredAttack())
//         {
//             return Task.CompletedTask;
//         }
//         Data internalData = GetInternalData<Data>();
//         if (internalData.commandToModify != null)
//         {
//             return Task.CompletedTask;
//         }
//         if (command.ModelSource != null && !(command.ModelSource is CardModel))
//         {
//             return Task.CompletedTask;
//         }
//         if (!command.DamageProps.IsPoweredAttack())
//         {
//             return Task.CompletedTask;
//         }
//         internalData.commandToModify = command;
//         internalData.amountWhenAttackStarted = Amount;
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner != dealer)
//         {
//             return 0m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         Data internalData = GetInternalData<Data>();
//         if (internalData.commandToModify != null && cardSource != null && cardSource != internalData.commandToModify.ModelSource)
//         {
//             return 0m;
//         }
//         if (internalData.commandToModify != null && internalData.commandToModify.Attacker != dealer)
//         {
//             return 0m;
//         }
//         return Amount;
//     }
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         Data internalData = GetInternalData<Data>();
//         if (command == internalData.commandToModify)
//         {
//             await PowerCmd.ModifyAmount(choiceContext, this, -internalData.amountWhenAttackStarted, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VigorPower;

/// `Data.commandToModify`, as the command's `AttackCommand::serial` (0 = null). The command's `ModelSource`
/// (null or a card) is kept in `PowerInst::card`; its `Attacker` is always the owner (guard in `BeforeAttack`).
const COMMAND_TO_MODIFY: usize = 0;
/// `Data.amountWhenAttackStarted`
const AMOUNT_WHEN_ATTACK_STARTED: usize = 1;

hooks! { impl Hooks<PowerRef> for VigorPower {
    fn before_attack(&self, cx: &mut Cx, me: PowerRef, command: &DamageCmd::AttackCommand) -> R {
        if command.attacker != Some(me.owner) {
            return Ok(());
        }
        if !command.damage_props.is_powered_attack() {
            return Ok(());
        }
        if cx.power(me).data[COMMAND_TO_MODIFY] != 0 {
            return Ok(());
        }
        let source_card = match command.model_source {
            None => None,
            Some(ModelRef::Card(c)) => Some(c),
            Some(_) => return Ok(()),
        };
        let amount = cx.power(me).amount;
        let p = cx.power_mut(me);
        p.data[COMMAND_TO_MODIFY] = command.serial() as i32;
        p.card = source_card;
        p.data[AMOUNT_WHEN_ATTACK_STARTED] = amount;
        Ok(())
    }

    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if Some(me.owner) != dealer {
            return Dec::ZERO;
        }
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        let p = g.power(me);
        // cardSource != commandToModify.ModelSource
        if p.data[COMMAND_TO_MODIFY] != 0 && card_source.is_some() && card_source != p.card {
            return Dec::ZERO;
        }
        // `commandToModify.Attacker != dealer` cannot hold: the attacker is the owner, and so is the dealer.
        Dec::from_i32(p.amount)
    }

    fn after_attack(&self, cx: &mut Cx, me: PowerRef, command: &mut DamageCmd::AttackCommand) -> R {
        let p = cx.power(me);
        // `command == internalData.commandToModify` (which is never reset)
        if p.data[COMMAND_TO_MODIFY] != 0 && command.serial() as i32 == p.data[COMMAND_TO_MODIFY] {
            let amount = p.data[AMOUNT_WHEN_ATTACK_STARTED];
            PowerCmd::modify_amount(cx, me, Dec::from_i32(-amount), None, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for VigorPower {}
