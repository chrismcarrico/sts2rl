//! Helpers shared by the `regent` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// Plain `DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target).Execute(ctx)`.
pub fn attack_target(cx: &mut Cx, me: CardUid, play: &CardPlay) -> R<(CreatureId, DamageCmd::AttackCommand)> {
    let target = play.target.expect("cardPlay.Target");
    let cmd = DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
    Ok((target, cmd))
}

/// `await PowerCmd.Apply<WeakPower>(..Weak..); await PowerCmd.Apply<VulnerablePower>(..Vulnerable..)` on one target.
pub fn weak_then_vulnerable(cx: &mut Cx, me: CardUid, target: CreatureId) -> R {
    PowerCmd::apply(cx, PowerId::WeakPower, target, cx.card(me).var(Var::WeakPower), Some(cx.owner_creature(me)), Some(me))?;
    PowerCmd::apply(cx, PowerId::VulnerablePower, target, cx.card(me).var(Var::VulnerablePower), Some(cx.owner_creature(me)), Some(me))?;
    Ok(())
}

/// `await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this)`
pub fn forge_var(cx: &mut Cx, me: CardUid) -> R {
    let amount = Dec::from_i32(cx.card(me).var_int(Var::Forge));
    ForgeCmd::forge(cx, cx.owner(me), amount, Some(ModelRef::Card(me)))?;
    Ok(())
}
