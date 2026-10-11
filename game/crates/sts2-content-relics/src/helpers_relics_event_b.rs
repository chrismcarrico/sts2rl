//! Helpers shared by the `relics-event-b` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `DynamicVars[key].Props` of a relic's `DamageVar` / `BlockVar`.
pub fn var_props(id: RelicId, key: Var) -> ValueProp {
    id.def().vars.iter().find(|v| v.key == key).unwrap_or_else(|| panic!("relic {id:?} has no var {key:?}")).props
}

/// `CardPoolModel.IsColorless` (true for the Colorless, Token, Event and Deprecated pools).
pub fn is_colorless_pool(pool: CardPoolId) -> bool {
    matches!(pool, CardPoolId::ColorlessCardPool | CardPoolId::TokenCardPool | CardPoolId::EventCardPool)
}

/// `CardModel.CanBeGeneratedByModifiers`: false for these curses, true for every other card.
fn can_be_generated_by_modifiers(c: CardId) -> bool {
    !matches!(
        c,
        CardId::Folly | CardId::Enthralled | CardId::CurseOfTheBell | CardId::Greed | CardId::PoorSleep | CardId::BadLuck | CardId::SporeMind | CardId::AscendersBane
    )
}

/// `from c in ModelDb.CardPool<CurseCardPool>().GetUnlockedCards(..) where c.CanBeGeneratedByModifiers orderby c.Id select c`
/// (NeowsBones, SereTalon).
pub fn available_curses() -> Vec<CardId> {
    let mut list: Vec<CardId> = CardFactory::unlocked_cards(CardPoolId::CurseCardPool).into_iter().filter(|c| can_be_generated_by_modifiers(*c)).collect();
    // `OrderBy` is a stable sort.
    list.sort_by_key(|c| c.sort_rank());
    list
}

/// The shared tail of `NeowsBones.AfterObtained` / head of `SereTalon.AfterObtained`: `count` distinct random
/// curses (Niche stream) added to the deck.
pub fn add_random_curses(cx: &mut Cx, count: i32) -> R {
    let mut available = available_curses();
    for _ in 0..count {
        let card_model = cx.rng(Stream::Niche).next_item(&available);
        // `availableCurses.Remove(cardModel)`; `CreateCard(null)` would throw in C#.
        let card_model = card_model.expect("no curse left to generate");
        if let Some(i) = available.iter().position(|c| *c == card_model) {
            available.remove(i);
        }
        let card = run::create_card(cx.g, card_model);
        CardPileCmd::add_to(cx, card, PileType::Deck)?;
    }
    Ok(())
}
