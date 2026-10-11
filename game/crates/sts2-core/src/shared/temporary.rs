//! `TemporaryStrengthPower` / `TemporaryDexterityPower` / `TemporaryFocusPower`: abstract bases
//! whose subclasses differ only in origin model (display) and sign.

use crate::cmd::power;
use crate::dotnet::Dec;
use crate::exec::{Cx, R};
use crate::gen::*;
use crate::state::*;

/// `_shouldIgnoreNextInstance`
pub const IGNORE_NEXT: usize = 0;

/// `ITemporaryPower.IgnoreNextInstance()`
pub fn ignore_next_instance(g: &mut Game, p: PowerRef) {
    g.power_mut(p).data[IGNORE_NEXT] = 1;
}

fn sign(positive: bool) -> Dec {
    if positive {
        Dec::ONE
    } else {
        Dec::from_i32(-1)
    }
}

pub fn before_applied(cx: &mut Cx, me: PowerRef, inner: PowerId, positive: bool, target: CreatureId, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    if cx.power(me).data[IGNORE_NEXT] != 0 {
        cx.power_mut(me).data[IGNORE_NEXT] = 0;
    } else {
        power::apply(cx, inner, target, sign(positive) * amount, applier, card_source)?;
    }
    Ok(())
}

pub fn after_power_amount_changed(cx: &mut Cx, me: PowerRef, inner: PowerId, positive: bool, changed: PowerRef, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
    if amount != Dec::from_i32(cx.power(me).amount) && changed == me {
        if cx.power(me).data[IGNORE_NEXT] != 0 {
            cx.power_mut(me).data[IGNORE_NEXT] = 0;
        } else {
            power::apply(cx, inner, me.owner, sign(positive) * amount, applier, card_source)?;
        }
    }
    Ok(())
}

pub fn after_side_turn_end(cx: &mut Cx, me: PowerRef, inner: PowerId, positive: bool, participants: &[CreatureId]) -> R {
    if participants.contains(&me.owner) {
        power::remove(cx, me)?;
        let amount = Dec::from_i32(cx.power(me).amount);
        power::apply(cx, inner, me.owner, -sign(positive) * amount, Some(me.owner), None)?;
    }
    Ok(())
}

/// Declares a `Temporary*Power` subclass: `temporary_power!(FlexPotionPower, StrengthPower, true);`
#[macro_export]
macro_rules! temporary_power {
    ($name:ident, $inner:ident, $positive:expr) => {
        pub struct $name;

        $crate::hooks! { impl Hooks<PowerRef> for $name {
            fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
                $crate::shared::temporary::after_power_amount_changed(cx, me, PowerId::$inner, $positive, power, amount, applier, card_source)
            }
            fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
                $crate::shared::temporary::after_side_turn_end(cx, me, PowerId::$inner, $positive, participants)
            }
        }}

        impl PowerBehavior for $name {
            fn before_applied(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, amount: Dec, applier: Option<CreatureId>, card_source: Option<CardUid>) -> R {
                $crate::shared::temporary::before_applied(cx, me, PowerId::$inner, $positive, target, amount, applier, card_source)
            }
            fn power_type(&self, _g: &Game, _me: PowerRef) -> PowerType {
                if $positive {
                    PowerType::Buff
                } else {
                    PowerType::Debuff
                }
            }
        }
    };
}
