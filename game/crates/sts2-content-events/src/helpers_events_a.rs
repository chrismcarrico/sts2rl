//! Helpers shared by the `events-a` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

use std::sync::OnceLock;

/// Index of [`zero_cost_not_x`] for `CardFilter::Custom` (assigned once, at registration).
static ZERO_COST_NOT_X: OnceLock<u16> = OnceLock::new();

/// `InfestedAutomaton.TouchCore` filter: `c.EnergyCost.Canonical == 0 && !c.EnergyCost.CostsX`.
fn zero_cost_not_x(c: CardId) -> bool {
    let d = c.def();
    d.cost == 0 && !d.cost_x
}

/// `CardFilter` for [`zero_cost_not_x`].
pub fn zero_cost_not_x_filter() -> CardFilter {
    CardFilter::Custom(*ZERO_COST_NOT_X.get().expect("events-a helpers not registered"))
}

/// Extra registrations (custom stun moves, ...).
pub fn register(r: &mut Registry) {
    let i = r.card_filter(zero_cost_not_x);
    let _ = ZERO_COST_NOT_X.set(i);
}

/// `List<CardModel>.StableShuffle(Rng)` with the event's own `Rng` (`ListExtensions.StableShuffle`):
/// `List.Sort()` by `CardModel.CompareTo` (ModelId, then upgrade level), then `UnstableShuffle`.
/// Same as `CardPileCmd::stable_shuffle_cards`, which only takes a run stream.
pub fn stable_shuffle_cards_event(cx: &mut Cx, list: &mut [CardUid]) {
    {
        let g: &Game = cx.g;
        sts2_core::dotnet::introsort::sort_by(list, |a, b| {
            if a == b {
                return std::cmp::Ordering::Equal;
            }
            let (ca, cb) = (g.card(*a), g.card(*b));
            ca.id.sort_rank().cmp(&cb.id.sort_rank()).then(ca.upgrade.cmp(&cb.upgrade))
        });
    }
    event::with_rng(cx, |r| r.shuffle(list));
}

/// `PileType.Deck.GetPile(Owner).Cards.Where(c => c?.IsUpgradable ?? false).ToList().StableShuffle(Rng).Take(count)`
/// followed by `CardCmd.Upgrade` on each (`DoorsOfLightAndDark.Light`, `BattlewornDummy.Resume` setting 2).
pub fn upgrade_random_deck_cards(cx: &mut Cx, count: usize) {
    let me = event::owner(cx.g);
    let mut list: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
    stable_shuffle_cards_event(cx, &mut list);
    for c in list.into_iter().take(count) {
        CardCmd::upgrade(cx.g, c);
    }
}
