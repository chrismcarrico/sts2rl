//! `Wither`'s members used by the monster that creates it (`Aeonglass`).

use crate::dec;
use crate::gen::Var;
use crate::state::*;

/// `Wither._fakeUpgradeLevel` (card `state` slot; only the card's title reads it).
pub const FAKE_UPGRADE_LEVEL: usize = 0;

/// `Wither.FakeUpgrade()`: `FakeUpgradeLevel++; DynamicVars.Damage.UpgradeValueBy(3m)`.
pub fn fake_upgrade(g: &mut Game, card: CardUid) {
    let c = g.card_mut(card);
    c.state[FAKE_UPGRADE_LEVEL] += 1;
    c.add_var(Var::Damage, dec!(3));
}
