//! Helpers shared by the `cards-shared` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target).Execute(ctx)`
/// (after `ArgumentNullException.ThrowIfNull(cardPlay.Target)`).
pub fn attack_target(cx: &mut Cx, me: CardUid, play: &CardPlay) -> R<DamageCmd::AttackCommand> {
    let target = play.target.expect("cardPlay.Target");
    DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)
}

/// `PowerCmd.Apply<T>(ctx, Owner.Creature, amount, Owner.Creature, this)`
pub fn apply_self(cx: &mut Cx, me: CardUid, id: PowerId, amount: Dec) -> R<Option<PowerRef>> {
    let p = cx.player_creature();
    PowerCmd::apply(cx, id, p, amount, Some(p), Some(me))
}

/// `CreatureCmd.Damage(ctx, Owner.Creature, amount, props, this)`: the dealer is the card's owner.
pub fn damage_self(cx: &mut Cx, me: CardUid, amount: Dec, props: ValueProp) -> R {
    let p = cx.player_creature();
    CreatureCmd::damage_one(cx, p, amount, props, Some(p), Some(me))?;
    Ok(())
}

/// `CreatureCmd.Damage(ctx, Owner.Creature, DynamicVars.X, this)`
pub fn damage_self_var(cx: &mut Cx, me: CardUid, key: Var) -> R {
    let (amount, props) = {
        let c = cx.card(me);
        (c.var(key), c.var_def(key).props)
    };
    damage_self(cx, me, amount, props)
}

/// `Owner.PlayerCombatState.AllCards` as a snapshot.
pub fn all_cards(g: &Game) -> Vec<CardUid> {
    let cb = g.combat();
    ALL_PILES.iter().flat_map(|p| cb.pile(*p).iter().copied()).collect()
}

/// `CardPile.MaxCardsInHand - PileType.Hand.GetPile(Owner).Cards.Count`
pub fn free_hand_slots(g: &Game) -> i32 {
    MAX_CARDS_IN_HAND as i32 - g.combat().hand.len() as i32
}
