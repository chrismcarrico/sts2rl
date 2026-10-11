// PORT-STATUS: done
//! `UnsettlingLamp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/UnsettlingLamp.cs`
//
// Hooks overridden in C#: BeforeCombatStart, BeforePowerAmountChanged, ModifyPowerAmountGivenMultiplicative, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class UnsettlingLamp : RelicModel
// {
//     private CardModel? _triggeringCard;
//     private List<PowerModel>? _doubledPowers;
//     private bool _isFinishedTriggering;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     private CardModel? TriggeringCard
//     {
//         get
//         {
//             return _triggeringCard;
//         }
//         set
//         {
//             AssertMutable();
//             _triggeringCard = value;
//         }
//     }
//     private List<PowerModel> DoubledPowers
//     {
//         get
//         {
//             AssertMutable();
//             if (_doubledPowers == null)
//             {
//                 _doubledPowers = new List<PowerModel>();
//             }
//             return _doubledPowers;
//         }
//     }
//     private bool IsFinishedTriggering
//     {
//         get
//         {
//             return _isFinishedTriggering;
//         }
//         set
//         {
//             AssertMutable();
//             _isFinishedTriggering = value;
//         }
//     }
//     public override Task BeforeCombatStart()
//     {
//         TriggeringCard = null;
//         DoubledPowers.Clear();
//         IsFinishedTriggering = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override Task BeforePowerAmountChanged(PowerModel power, decimal amount, Creature target, Creature? applier, CardModel? cardSource)
//     {
//         if (TriggeringCard != null)
//         {
//             return Task.CompletedTask;
//         }
//         if (IsFinishedTriggering)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardSource == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (applier != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (target.Side == Owner.Creature.Side)
//         {
//             return Task.CompletedTask;
//         }
//         if (!power.IsVisible)
//         {
//             return Task.CompletedTask;
//         }
//         if (power.GetTypeForAmount(amount) != PowerType.Debuff)
//         {
//             return Task.CompletedTask;
//         }
//         TriggeringCard = cardSource;
//         DoubledPowers.Add(power);
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyPowerAmountGivenMultiplicative(PowerModel power, Creature giver, decimal amount, Creature? target, CardModel? cardSource)
//     {
//         if (TriggeringCard == null)
//         {
//             return 1m;
//         }
//         if (cardSource != TriggeringCard)
//         {
//             return 1m;
//         }
//         if (IsFinishedTriggering)
//         {
//             return 1m;
//         }
//         if (HasDoubledTemporaryPowerSource(power))
//         {
//             return 1m;
//         }
//         if (power.GetTypeForAmount(amount) != PowerType.Debuff)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card != TriggeringCard)
//         {
//             return Task.CompletedTask;
//         }
//         if (IsFinishedTriggering)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         IsFinishedTriggering = true;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         TriggeringCard = null;
//         DoubledPowers.Clear();
//         IsFinishedTriggering = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     private bool HasDoubledTemporaryPowerSource(PowerModel power)
//     {
//         return DoubledPowers.OfType<ITemporaryPower>().Any((ITemporaryPower p) => p.InternallyAppliedPower.GetType() == power.GetType());
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UnsettlingLamp;

/// `_triggeringCard`: the card's uid + 1, 0 for null.
const TRIGGERING_CARD: usize = 0;
/// `_doubledPowers`: at most one power is ever added per combat (adding sets `TriggeringCard`, which
/// blocks further adds), and it is only read through `HasDoubledTemporaryPowerSource`, so the slot
/// holds that power's `ITemporaryPower.InternallyAppliedPower` id + 1 (0: empty or not temporary).
const DOUBLED_TEMPORARY_INNER: usize = 1;
/// `_isFinishedTriggering`
const IS_FINISHED_TRIGGERING: usize = 2;

fn triggering_card(g: &Game, me: RelicRef) -> Option<CardUid> {
    match g.relic(me).unwrap().state[TRIGGERING_CARD] {
        0 => None,
        n => Some(CardUid((n - 1) as u32)),
    }
}

/// `ITemporaryPower.InternallyAppliedPower` of the three `Temporary*Power` families.
fn internally_applied_power(id: PowerId) -> Option<PowerId> {
    match id.def().base {
        PowerBase::None => None,
        PowerBase::TemporaryStrength => Some(PowerId::StrengthPower),
        PowerBase::TemporaryDexterity => Some(PowerId::DexterityPower),
        PowerBase::TemporaryFocus => Some(PowerId::FocusPower),
    }
}

/// `PowerModel.GetTypeForAmount(customAmount)` given the power's `Type`.
fn type_for_amount(id: PowerId, ty: PowerType, amount: Dec) -> PowerType {
    let d = id.def();
    if d.stack == PowerStackType::Counter && d.allow_negative && amount < Dec::ZERO {
        return PowerType::Debuff;
    }
    if !d.allow_negative && ty == PowerType::Debuff && amount < Dec::ZERO {
        return PowerType::Buff;
    }
    ty
}

fn reset(cx: &mut Cx, me: RelicRef) {
    let r = cx.relic_mut(me).unwrap();
    r.state[TRIGGERING_CARD] = 0;
    r.state[DOUBLED_TEMPORARY_INNER] = 0;
    r.state[IS_FINISHED_TRIGGERING] = 0;
}

hooks! { impl Hooks<RelicRef> for UnsettlingLamp {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        reset(cx, me);
        Ok(())
    }

    fn before_power_amount_changed(&self, cx: &mut Cx, me: RelicRef, power: PowerRef, amount: Dec, target: CreatureId, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
        if triggering_card(cx.g, me).is_some() {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[IS_FINISHED_TRIGGERING] != 0 {
            return Ok(());
        }
        let Some(card_source) = card_source else { return Ok(()) };
        if applier != Some(cx.player_creature()) {
            return Ok(());
        }
        if cx.creature(target).side == cx.creature(cx.player_creature()).side {
            return Ok(());
        }
        // `power.IsVisible`: `IsVisibleInternal` is never overridden and the target is an enemy, so it is always true.
        let id = cx.power(power).id;
        let ty = power_b(id).power_type(cx.g, power);
        if type_for_amount(id, ty, amount) != PowerType::Debuff {
            return Ok(());
        }
        let r = cx.relic_mut(me).unwrap();
        r.state[TRIGGERING_CARD] = card_source.0 as i32 + 1;
        r.state[DOUBLED_TEMPORARY_INNER] = internally_applied_power(id).map_or(0, |p| p as i32 + 1);
        Ok(())
    }

    fn modify_power_amount_given_multiplicative(&self, g: &Game, me: RelicRef, power: PowerId, giver: CreatureId, amount: Dec, _target: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        let Some(triggering) = triggering_card(g, me) else { return Dec::ONE };
        if card_source != Some(triggering) {
            return Dec::ONE;
        }
        let r = g.relic(me).unwrap();
        if r.state[IS_FINISHED_TRIGGERING] != 0 {
            return Dec::ONE;
        }
        // `HasDoubledTemporaryPowerSource(power)`
        if r.state[DOUBLED_TEMPORARY_INNER] == power as i32 + 1 {
            return Dec::ONE;
        }
        // The hook passes the power's id, not the instance. `Type` is computed only by the
        // `Temporary*Power` families, whose implementation does not look at the instance.
        // (core request: relics-combat/power-type-by-id)
        let ty = if power.def().base == PowerBase::None { power.def().ty } else { power_b(power).power_type(g, PowerRef { owner: giver, uid: PowerUid(0) }) };
        if type_for_amount(power, ty, amount) != PowerType::Debuff {
            return Dec::ONE;
        }
        dec!(2)
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        if Some(play.card) != triggering_card(cx.g, me) {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[IS_FINISHED_TRIGGERING] != 0 {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[IS_FINISHED_TRIGGERING] = 1;
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        reset(cx, me);
        Ok(())
    }
}}

impl RelicBehavior for UnsettlingLamp {}
