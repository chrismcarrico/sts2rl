// PORT-STATUS: done
//! `GigantificationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GigantificationPower.cs`
//
// Hooks overridden in C#: BeforeAttack, ModifyDamageMultiplicative, AfterAttack
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GigantificationPower : PowerModel
// {
//     private class Data
//     {
//         public AttackCommand? commandToModify;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeAttack(AttackCommand command)
//     {
//         if (!(command.ModelSource is CardModel cardModel))
//         {
//             return Task.CompletedTask;
//         }
//         if (cardModel.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardModel.Type != CardType.Attack)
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
//         internalData.commandToModify = command;
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner.Creature != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         Data internalData = GetInternalData<Data>();
//         if (internalData.commandToModify == null || cardSource == internalData.commandToModify.ModelSource)
//         {
//             return 3m;
//         }
//         return 1m;
//     }
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         Data internalData = GetInternalData<Data>();
//         if (command == internalData.commandToModify)
//         {
//             internalData.commandToModify = null;
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GigantificationPower;

// `Data.commandToModify` is an `AttackCommand` reference. The engine passes commands by value, so the reference
// is kept the way `VigorPower` keeps its own: a flag, the command's `ModelSource` card (`PowerInst::card`) and
// the nesting depth at which the command started. `BeforeAttack`/`AfterAttack` are strictly nested, so "the
// command at the recorded depth, the first time that depth closes" is that command.

/// 0: `commandToModify == null`; 1: set.
const COMMAND: usize = 0;
/// Number of attack commands currently executing (as seen by this power).
const DEPTH: usize = 1;
/// `DEPTH` of `commandToModify`.
const COMMAND_DEPTH: usize = 2;

hooks! { impl Hooks<PowerRef> for GigantificationPower {
    fn before_attack(&self, cx: &mut Cx, me: PowerRef, command: &DamageCmd::AttackCommand) -> R {
        cx.power_mut(me).data[DEPTH] += 1;
        let Some(ModelRef::Card(card_model)) = command.model_source else {
            return Ok(());
        };
        // `cardModel.Owner.Creature != Owner`
        if cx.player_creature() != me.owner {
            return Ok(());
        }
        if cx.card(card_model).ty() != CardType::Attack {
            return Ok(());
        }
        if !command.damage_props.is_powered_attack() {
            return Ok(());
        }
        if cx.power(me).data[COMMAND] != 0 {
            return Ok(());
        }
        let p = cx.power_mut(me);
        p.data[COMMAND] = 1;
        p.card = Some(card_model);
        p.data[COMMAND_DEPTH] = p.data[DEPTH];
        Ok(())
    }

    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        let Some(card_source) = card_source else {
            return Dec::ONE;
        };
        // `cardSource.Owner.Creature != Owner`
        if g.player_creature() != me.owner {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        let p = g.power(me);
        if p.data[COMMAND] == 0 || Some(card_source) == p.card {
            return dec!(3);
        }
        Dec::ONE
    }

    fn after_attack(&self, cx: &mut Cx, me: PowerRef, _command: &mut DamageCmd::AttackCommand) -> R {
        let p = cx.power_mut(me);
        let is_command = p.data[COMMAND] == 1 && p.data[DEPTH] == p.data[COMMAND_DEPTH];
        p.data[DEPTH] -= 1;
        if is_command {
            p.data[COMMAND] = 0;
            p.card = None;
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for GigantificationPower {}
