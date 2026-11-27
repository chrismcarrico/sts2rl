//! Port of `CardFactory` (the in-combat and transformation parts; reward and merchant
//! generation live with the run layer).

use crate::combat;
use crate::dotnet::Rng;
use crate::gen::*;
use crate::run;
use crate::state::*;
use crate::types::*;

/// `CardPoolModel.GetUnlockedCards(unlockState, constraint)` for single player with everything
/// unlocked: the pool in declared order minus multiplayer-only cards.
pub fn unlocked_cards(pool: CardPoolId) -> Vec<CardId> {
    card_pools_members(pool).iter().copied().filter(|c| c.def().mp != MpConstraint::MultiplayerOnly).collect()
}

/// Whether a card's `MultiplayerConstraint` allows it with this game's number of players.
pub fn allowed_for_player_count(g: &Game, c: CardId) -> bool {
    match c.def().mp {
        MpConstraint::MultiplayerOnly => g.is_multiplayer(),
        MpConstraint::SingleplayerOnly => !g.is_multiplayer(),
        MpConstraint::None => true,
    }
}

/// [`unlocked_cards`] for this game's number of players.
pub fn unlocked_cards_for(g: &Game, pool: CardPoolId) -> Vec<CardId> {
    card_pools_members(pool).iter().copied().filter(|c| allowed_for_player_count(g, *c)).collect()
}

/// `Owner.Character.CardPool.GetUnlockedCards(...)`
pub fn character_cards(g: &Game, p: PlayerId) -> Vec<CardId> {
    unlocked_cards_for(g, g.player(p).character.def().card_pool.expect("character has a card pool"))
}

/// `CardFactory.FilterForPlayerCount`
fn filter_for_player_count(g: &Game, cards: Vec<CardId>) -> Vec<CardId> {
    cards.into_iter().filter(|c| allowed_for_player_count(g, *c)).collect()
}

/// `CardFactory.FilterForCombat`: generatable, not Basic/Ancient/Event, distinct.
pub fn filter_for_combat(cards: &[CardId]) -> Vec<CardId> {
    let mut out: Vec<CardId> = Vec::with_capacity(cards.len());
    for &c in cards {
        let d = c.def();
        if d.gen_in_combat && !matches!(d.rarity, CardRarity::Basic | CardRarity::Ancient | CardRarity::Event) && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// `CardFactory.GetDistinctForCombat(player, cards, count, rng)`: shuffles the whole filtered
/// pool with `stream` and creates the first `count` as combat cards.
pub fn get_distinct_for_combat(g: &mut Game, p: PlayerId, cards: &[CardId], count: usize, stream: Stream) -> Vec<CardUid> {
    let cards = filter_for_player_count(g, cards.to_vec());
    let mut pool = filter_for_combat(&cards);
    g.rng(stream).shuffle(&mut pool);
    pool.into_iter().take(count).map(|c| combat::create_card(g, p, c)).collect()
}

/// `CardFactory.GetForCombat(player, cards, count, rng)`: `count` independent picks.
pub fn get_for_combat(g: &mut Game, p: PlayerId, cards: &[CardId], count: usize, stream: Stream) -> Vec<CardUid> {
    let options = filter_for_player_count(g, filter_for_combat(cards));
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        if let Some(c) = g.rng(stream).next_item(&options) {
            out.push(combat::create_card(g, p, c));
        }
    }
    out
}

/// `CardFactory.GetFilteredTransformationOptions`
fn filtered_transformation_options(g: &Game, original: CardUid, options: &[CardId], is_in_combat: bool) -> Vec<CardId> {
    let o = g.card(original);
    let keep_rarity = !matches!(o.rarity(), CardRarity::Status | CardRarity::Curse);
    let out: Vec<CardId> = options
        .iter()
        .copied()
        .filter(|c| !keep_rarity || matches!(c.def().rarity, CardRarity::Common | CardRarity::Uncommon | CardRarity::Rare))
        .filter(|c| !is_in_combat || c.def().gen_in_combat)
        .filter(|c| *c != o.id)
        .collect();
    let out = filter_for_player_count(g, out);
    assert!(!out.is_empty(), "All transformation options provided are invalid!");
    out
}

/// `CardFactory.GetDefaultTransformationOptions(original, isInCombat)`
pub fn default_transformation_options(g: &Game, original: CardUid, is_in_combat: bool) -> Vec<CardId> {
    let o = g.card(original);
    let use_own_pool = o.ty() != CardType::Quest && !matches!(o.rarity(), CardRarity::Event | CardRarity::Ancient | CardRarity::Token);
    let pool = if use_own_pool { o.def().pool.expect("card has a pool") } else { CardPoolId::ColorlessCardPool };
    filtered_transformation_options(g, original, &unlocked_cards_for(g, pool), is_in_combat)
}

/// `CardScope.CreateCard`: a combat card when the original is in combat, a run card otherwise.
///
/// C# `CardScope` is `CombatState ?? Owner.Creature.CombatState ?? RunState`, so a *deck* card
/// transformed while a combat exists is created through the combat state there. In C# that only
/// decides which `_allCards` list holds the object; here a combat-scope card is detached from its
/// pile at combat end and freed with the combat, which must not happen to a card that
/// `CardCmd.Transform` puts into the deck. The replacement of a deck card is therefore a run card.
fn create_in_scope_of(g: &mut Game, original: CardUid, id: CardId) -> CardUid {
    let owner = g.card(original).owner;
    if g.card(original).pile.is_combat_pile() && g.in_combat() {
        combat::create_card(g, owner, id)
    } else {
        run::create_card(g, owner, id)
    }
}

/// `CardFactory.CreateRandomCardForTransform(original, isInCombat, rng)`
pub fn create_random_card_for_transform(g: &mut Game, original: CardUid, is_in_combat: bool, rng: &mut Rng) -> CardUid {
    let options = default_transformation_options(g, original, is_in_combat);
    let id = rng.next_item(&options).expect("non-empty");
    create_in_scope_of(g, original, id)
}

/// `CardFactory.CreateRandomCardForTransform(original, options, isInCombat, rng)`
pub fn create_random_card_for_transform_from(g: &mut Game, original: CardUid, options: &[CardId], is_in_combat: bool, rng: &mut Rng) -> CardUid {
    let options = filtered_transformation_options(g, original, options, is_in_combat);
    let id = rng.next_item(&options).expect("non-empty");
    create_in_scope_of(g, original, id)
}

/// `CardRarity.GetNextHighestRarityWithWrapping()`
pub fn next_highest_rarity_with_wrapping(r: CardRarity) -> CardRarity {
    match r {
        CardRarity::Basic => CardRarity::Common,
        CardRarity::Common => CardRarity::Uncommon,
        CardRarity::Uncommon => CardRarity::Rare,
        CardRarity::Rare => CardRarity::Common,
        _ => CardRarity::None,
    }
}

/// `CardFactory.GetNextAllowedRarity`
pub fn next_allowed_rarity(mut rarity: CardRarity, is_allowed: &dyn Fn(CardRarity) -> bool) -> CardRarity {
    let mut seen = vec![rarity];
    while !is_allowed(rarity) && rarity != CardRarity::None {
        rarity = next_highest_rarity_with_wrapping(rarity);
        if seen.contains(&rarity) {
            return CardRarity::None;
        }
        seen.push(rarity);
    }
    rarity
}
