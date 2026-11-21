//! Helpers shared by the `relics-event-a` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `(EnchantmentModel)original.Enchantment.MutableClone()` followed by
/// `CardCmd.Enchant(clone, card, clone.Amount)`: the clone keeps the original's fields.
pub fn enchant_with_clone_of(g: &mut Game, original: CardUid, card: CardUid) {
    let Some(e) = g.card(original).enchant.clone() else { return };
    CardCmd::enchant(g, e.id, card, Dec::from_i32(e.amount));
    if let Some(n) = g.card_mut(card).enchant.as_mut() {
        n.state = e.state;
        n.disabled = e.disabled;
    }
}

/// `CardFactory.FilterForPlayerCount(cards, player.RunState)`: multiplayer-only cards are kept with
/// several players, single-player-only cards with one.
fn filter_for_player_count(g: &Game, cards: Vec<CardId>) -> Vec<CardId> {
    // MP: `Players.Count > 1` keeps `MultiplayerOnly` cards and drops `SingleplayerOnly` ones.
    let drop = if g.players.len() > 1 { MpConstraint::SingleplayerOnly } else { MpConstraint::MultiplayerOnly };
    cards.into_iter().filter(|c| c.def().mp != drop).collect()
}

/// `CardFactory.CreateForReward(player, cardCount, options)` with the player-count filter applied as in C#.
// MP-APPROX: `rewards::create_for_reward` always drops multiplayer-only cards (a single-player
// `FilterForPlayerCount`), which leaves `MassiveScroll`'s pool empty; this is the same algorithm with the
// player-count filter (see port/core_requests/mp-relics-b.md). It matches the core function for every
// pool without multiplayer-only cards.
pub fn create_for_reward_for_player_count(cx: &mut Cx, who: PlayerId, count: usize, options: &CardCreationOptions) -> R<Vec<CardUid>> {
    let mut options = options.clone();
    let mut blacklist: Vec<CardId> = Vec::new();
    let mut cards: Vec<CardUid> = Vec::new();
    for _ in 0..count {
        hook::modify_card_reward_creation_options(cx, who, &mut options)?;
        let pool = sts2_core::dotnet::linq::except(&options.possible_cards(), &blacklist);
        let pool = filter_for_player_count(cx.g, pool);
        let items: Vec<CardId> = if options.rarity_odds == CardRarityOddsType::Uniform {
            pool.iter().copied().filter(|c| !matches!(c.def().rarity, CardRarity::Basic | CardRarity::Ancient)).collect()
        } else {
            let mut allowed: Vec<CardRarity> = Vec::new();
            for c in &pool {
                if !allowed.contains(&c.def().rarity) {
                    allowed.push(c.def().rarity);
                }
            }
            // `CardFactory.RollForRarity`
            let change = options.flags.contains(CardCreationFlags::FORCE_RARITY_ODDS_CHANGE)
                || (options.source == CardCreationSource::Encounter
                    && matches!(options.rarity_odds, CardRarityOddsType::RegularEncounter | CardRarityOddsType::EliteEncounter | CardRarityOddsType::BossEncounter));
            let rarity = if change { odds::roll_card_rarity(cx.g, who, options.rarity_odds) } else { odds::roll_card_rarity_with_base_odds(cx.g, who, options.rarity_odds) };
            let selected = CardFactory::next_allowed_rarity(rarity, &|r| allowed.contains(&r));
            assert!(selected != CardRarity::None, "Tried to create a card for a reward, but we couldn't generate a valid rarity!");
            pool.iter().copied().filter(|c| c.def().rarity == selected).collect()
        };
        let rng = options.rng_override.unwrap_or(RngSel::Player(who, PStream::Rewards));
        let id = run::with_rng(cx.g, rng, |_, r| r.next_item(&items)).expect("Tried to create a card for a reward, but we couldn't generate a valid card!");
        let c = run::create_card(cx.g, who, id);
        blacklist.push(id);
        cards.push(c);
        if !options.flags.contains(CardCreationFlags::NO_UPGRADE_ROLL) {
            rewards::roll_for_upgrade(cx, c, Dec::ZERO, rng);
        }
    }
    if !options.flags.contains(CardCreationFlags::NO_MODIFY_HOOKS) {
        let mods = hook::try_modify_card_reward_options(cx, who, &mut cards, &options)?;
        hook::after_modifying_card_reward_options(cx, &mods)?;
    }
    Ok(cards)
}
