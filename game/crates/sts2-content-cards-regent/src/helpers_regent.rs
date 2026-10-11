//! Helpers shared by the `regent` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, RunState.CardMultiplayerConstraint)`
pub fn colorless_cards() -> Vec<CardId> {
    CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool)
}

/// `card.VisualCardPool.IsColorless`.
/// `IsColorless` is true for the Colorless, Event and Token pools (and the Deprecated pool, which has no
/// cards here). `VisualCardPool` is `Pool` except for the event cards that are drawn with a class frame.
pub fn is_visually_colorless(g: &Game, card: CardUid) -> bool {
    let c = g.card(card);
    // Cards overriding `VisualCardPool` with a character pool (never colorless).
    if matches!(
        c.id,
        CardId::Rebound
            | CardId::RipAndTear
            | CardId::Entrench
            | CardId::HelloWorld
            | CardId::Outmaneuver
            | CardId::Distraction
            | CardId::Caltrops
            | CardId::DualWield
            | CardId::Clash
            | CardId::Stack
    ) {
        return false;
    }
    matches!(c.def().pool, Some(CardPoolId::ColorlessCardPool | CardPoolId::EventCardPool | CardPoolId::TokenCardPool))
}

/// Plain `DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target).Execute(ctx)`.
pub fn attack_target(cx: &mut Cx, me: CardUid, play: &CardPlay) -> R<(CreatureId, DamageCmd::AttackCommand)> {
    let target = play.target.expect("cardPlay.Target");
    let cmd = DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
    Ok((target, cmd))
}

/// `await PowerCmd.Apply<WeakPower>(..Weak..); await PowerCmd.Apply<VulnerablePower>(..Vulnerable..)` on one target.
pub fn weak_then_vulnerable(cx: &mut Cx, me: CardUid, target: CreatureId) -> R {
    PowerCmd::apply(cx, PowerId::WeakPower, target, cx.card(me).var(Var::WeakPower), Some(cx.player_creature()), Some(me))?;
    PowerCmd::apply(cx, PowerId::VulnerablePower, target, cx.card(me).var(Var::VulnerablePower), Some(cx.player_creature()), Some(me))?;
    Ok(())
}

/// `await PowerCmd.Apply<T>(choiceContext, Owner.Creature, amount, Owner.Creature, this)`
pub fn apply_self(cx: &mut Cx, me: CardUid, id: PowerId, amount: Dec) -> R<Option<PowerRef>> {
    PowerCmd::apply(cx, id, cx.player_creature(), amount, Some(cx.player_creature()), Some(me))
}

/// `await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this)`
pub fn forge_var(cx: &mut Cx, me: CardUid) -> R {
    let amount = Dec::from_i32(cx.card(me).var_int(Var::Forge));
    ForgeCmd::forge(cx, amount, Some(ModelRef::Card(me)))?;
    Ok(())
}
