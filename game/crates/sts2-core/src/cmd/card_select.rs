//! Port of `CardSelectCmd` / `RelicSelectCmd`: every way the game asks the player to pick cards.
//!
//! Each function reproduces the C# auto-resolution rules (no decision is raised when there is
//! nothing to decide) and otherwise raises a [`ChoiceRequest`] through [`Cx::choose`].

use crate::card;
use crate::cmd::card as card_cmd;
use crate::dispatch as hook;
use crate::exec::{ChoiceItem, ChoiceRequest, Cx, Prompt, SelectKind, R};
use crate::gen::*;
use crate::state::*;
use crate::types::*;

/// `CardSelectorPrefs`
#[derive(Clone, Copy, Debug)]
pub struct Prefs {
    pub prompt: Prompt,
    pub min: i32,
    pub max: i32,
    pub require_manual_confirmation: bool,
    pub cancelable: bool,
}

impl Prefs {
    /// `new CardSelectorPrefs(prompt, selectCount)`
    pub fn new(prompt: Prompt, count: i32) -> Prefs {
        Prefs::range(prompt, count, count)
    }
    /// `new CardSelectorPrefs(prompt, minCount, maxCount)`
    pub fn range(prompt: Prompt, min: i32, max: i32) -> Prefs {
        Prefs { prompt, min, max, require_manual_confirmation: min >= 0 && min != max, cancelable: false }
    }
    pub fn exhaust(count: i32) -> Prefs {
        Prefs::new(Prompt::Exhaust, count)
    }
    pub fn discard(count: i32) -> Prefs {
        Prefs::new(Prompt::Discard, count)
    }
    pub fn upgrade(count: i32) -> Prefs {
        Prefs::new(Prompt::Upgrade, count)
    }
    pub fn transform(count: i32) -> Prefs {
        Prefs::new(Prompt::Transform, count)
    }
    pub fn remove(count: i32) -> Prefs {
        Prefs::new(Prompt::Remove, count)
    }
    pub fn enchant(count: i32) -> Prefs {
        Prefs::new(Prompt::Enchant, count)
    }
    /// A model's own `SelectionScreenPrompt`.
    pub fn source(count: i32) -> Prefs {
        Prefs::new(Prompt::Source, count)
    }
    pub fn with_manual_confirmation(mut self) -> Prefs {
        self.require_manual_confirmation = true;
        self
    }
    pub fn cancelable(mut self) -> Prefs {
        self.cancelable = true;
        self
    }
}

pub type Filter<'a> = Option<&'a dyn Fn(&Game, CardUid) -> bool>;

fn apply_filter(g: &Game, cards: &[CardUid], filter: Filter) -> Vec<CardUid> {
    match filter {
        Some(f) => cards.iter().copied().filter(|c| f(g, *c)).collect(),
        None => cards.to_vec(),
    }
}

fn ask(cx: &mut Cx, p: PlayerId, kind: SelectKind, options: &[CardUid], prefs: &Prefs, source: Option<ModelRef>, pile: PileType) -> R<Vec<CardUid>> {
    let n = options.len() as i32;
    let req = ChoiceRequest {
        player: p,
        kind,
        cards: options.to_vec(),
        option_count: options.len() as u16,
        min: prefs.min.clamp(0, n) as u16,
        max: prefs.max.clamp(0, n) as u16,
        can_skip: prefs.cancelable,
        source,
        prompt: prefs.prompt,
        pile,
        groups: Vec::new(),
        items: Vec::new(),
        page: None,
        board: None,
    };
    let picks = cx.choose(req)?;
    Ok(picks.into_iter().map(|i| options[i as usize]).collect())
}

/// `CardSelectCmd.FromHand(ctx, player, prefs, filter, source)`
pub fn from_hand(cx: &mut Cx, p: PlayerId, prefs: Prefs, filter: Filter, source: ModelRef) -> R<Vec<CardUid>> {
    from_hand_kind(cx, p, SelectKind::Hand, prefs, filter, source)
}

/// `CardSelectCmd.FromHandForDiscard(ctx, player, prefs, filter, source)`
pub fn from_hand_for_discard(cx: &mut Cx, p: PlayerId, prefs: Prefs, filter: Filter, source: ModelRef) -> R<Vec<CardUid>> {
    from_hand_kind(cx, p, SelectKind::HandForDiscard, prefs, filter, source)
}

fn from_hand_kind(cx: &mut Cx, p: PlayerId, kind: SelectKind, prefs: Prefs, filter: Filter, source: ModelRef) -> R<Vec<CardUid>> {
    if hook::is_over_or_ending(cx.g) {
        return Ok(Vec::new());
    }
    let list = apply_filter(cx.g, &cx.pc(p).hand, filter);
    if list.is_empty() {
        return Ok(list);
    }
    if !prefs.require_manual_confirmation && list.len() as i32 <= prefs.min {
        return Ok(list);
    }
    // The hand is read when the selection is shown.
    cx.begin_choice()?;
    let list = apply_filter(cx.g, &cx.pc(p).hand, filter);
    if list.is_empty() {
        return Ok(list);
    }
    ask(cx, p, kind, &list, &prefs, Some(source), PileType::Hand)
}

/// `CardSelectCmd.FromHandForUpgrade(ctx, player, source)`
pub fn from_hand_for_upgrade(cx: &mut Cx, p: PlayerId, source: ModelRef) -> R<Option<CardUid>> {
    if hook::is_over_or_ending(cx.g) {
        return Ok(None);
    }
    let list: Vec<CardUid> = cx.pc(p).hand.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
    if list.len() <= 1 {
        return Ok(list.first().copied());
    }
    Ok(ask(cx, p, SelectKind::HandForUpgrade, &list, &Prefs::upgrade(1), Some(source), PileType::Hand)?.first().copied())
}

/// `CardSelectCmd.FromCombatPile(ctx, pile, player, prefs, filter)`
pub fn from_combat_pile(cx: &mut Cx, p: PlayerId, pile: PileType, prefs: Prefs, filter: Filter) -> R<Vec<CardUid>> {
    if hook::is_ending(cx.g) {
        return Ok(Vec::new());
    }
    assert!(pile.is_combat_pile(), "Cannot perform on a non combat pile");
    let mut list = apply_filter(cx.g, cx.pc(p).pile(pile), filter);
    if list.is_empty() {
        return Ok(list);
    }
    if !prefs.require_manual_confirmation && list.len() as i32 <= prefs.min {
        return Ok(list);
    }
    // `NCombatPileCardSelectScreen.Create(pile, prefs, filter)`: the pile is read when the screen opens.
    cx.begin_choice()?;
    list = apply_filter(cx.g, cx.pc(p).pile(pile), filter);
    if list.is_empty() {
        return Ok(list);
    }
    if pile == PileType::Draw {
        // The draw pile is shown sorted (rarity, then id) so its order is not revealed.
        let g = &*cx.g;
        list.sort_by(|a, b| {
            let (ca, cb) = (g.card(*a), g.card(*b));
            (ca.rarity() as u8).cmp(&(cb.rarity() as u8)).then(ca.id.sort_rank().cmp(&cb.id.sort_rank()))
        });
    }
    ask(cx, p, SelectKind::CombatPile, &list, &prefs, None, pile)
}

/// `CardSelectCmd.FromChooseACardScreen(ctx, cards, player, canSkip)`
pub fn from_choose_a_card_screen(cx: &mut Cx, p: PlayerId, cards: &[CardUid], can_skip: bool) -> R<Option<CardUid>> {
    assert!(cards.len() <= 3, "Only works with less than 3 cards");
    if cards.is_empty() {
        return Ok(None);
    }
    let mut prefs = Prefs::new(Prompt::None, 1);
    prefs.cancelable = can_skip;
    let chosen = ask(cx, p, SelectKind::ChooseACard, cards, &prefs, None, PileType::None)?.first().copied();
    if let Some(c) = chosen {
        crate::coverage::passive_card(cx.card(c).id);
    }
    Ok(chosen)
}

/// `CardSelectCmd.FromSimpleGrid(ctx, cards, player, prefs)`
pub fn from_simple_grid(cx: &mut Cx, p: PlayerId, cards: &[CardUid], prefs: Prefs) -> R<Vec<CardUid>> {
    simple_grid(cx, p, SelectKind::SimpleGrid, cards, prefs)
}

/// `CardSelectCmd.FromSimpleGridForRewards(ctx, cards, player, prefs)`
pub fn from_simple_grid_for_rewards(cx: &mut Cx, p: PlayerId, cards: &[CardUid], prefs: Prefs) -> R<Vec<CardUid>> {
    simple_grid(cx, p, SelectKind::SimpleGridForRewards, cards, prefs)
}

fn simple_grid(cx: &mut Cx, p: PlayerId, kind: SelectKind, cards: &[CardUid], prefs: Prefs) -> R<Vec<CardUid>> {
    if hook::is_ending(cx.g) || cards.is_empty() {
        return Ok(Vec::new());
    }
    if !prefs.require_manual_confirmation && cards.len() as i32 <= prefs.min {
        return Ok(cards.to_vec());
    }
    ask(cx, p, kind, cards, &prefs, None, PileType::None)
}

/// `CardSelectCmd.FromChooseABundleScreen(player, bundles)`: returns the chosen bundle's index.
pub fn from_choose_a_bundle_screen(cx: &mut Cx, p: PlayerId, bundles: &[Vec<CardUid>]) -> R<Option<usize>> {
    if hook::is_ending(cx.g) || bundles.is_empty() {
        return Ok(None);
    }
    let req = ChoiceRequest {
        player: p,
        kind: SelectKind::ChooseABundle,
        cards: bundles.iter().flatten().copied().collect(),
        option_count: bundles.len() as u16,
        min: 1,
        max: 1,
        can_skip: false,
        source: None,
        prompt: Prompt::None,
        pile: PileType::None,
        groups: bundles.iter().map(|b| b.len() as u16).collect(),
        items: Vec::new(),
        page: None,
        board: None,
    };
    Ok(cx.choose(req)?.first().map(|i| *i as usize))
}

/// `CardSelectCmd.FromDeckForUpgrade(player, prefs)`
pub fn from_deck_for_upgrade(cx: &mut Cx, p: PlayerId, prefs: Prefs) -> R<Vec<CardUid>> {
    let list: Vec<CardUid> = cx.player(p).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
    if list.is_empty() {
        return Ok(list);
    }
    if list.len() as i32 <= prefs.min && !prefs.require_manual_confirmation {
        return Ok(list);
    }
    ask(cx, p, SelectKind::DeckForUpgrade, &list, &prefs, None, PileType::Deck)
}

/// `CardSelectCmd.FromDeckForTransformation(player, prefs)`
pub fn from_deck_for_transformation(cx: &mut Cx, p: PlayerId, prefs: Prefs) -> R<Vec<CardUid>> {
    let list: Vec<CardUid> =
        cx.player(p).deck.iter().copied().filter(|c| cx.card(*c).ty() != CardType::Quest && card::is_transformable(cx.g, *c)).collect();
    if list.is_empty() {
        return Ok(list);
    }
    if list.len() as i32 <= prefs.min && !prefs.require_manual_confirmation {
        return Ok(list);
    }
    ask(cx, p, SelectKind::DeckForTransformation, &list, &prefs, None, PileType::Deck)
}

/// `CardSelectCmd.FromDeckForEnchantment(player, enchantment, amount, additionalFilter, prefs)`
pub fn from_deck_for_enchantment(cx: &mut Cx, p: PlayerId, enchantment: EnchantmentId, filter: Filter, prefs: Prefs) -> R<Vec<CardUid>> {
    let cards: Vec<CardUid> = cx
        .player(p)
        .deck
        .iter()
        .copied()
        .filter(|c| card_cmd::can_enchant(cx.g, enchantment, *c) && filter.is_none_or(|f| f(cx.g, *c)))
        .collect();
    from_deck_for_enchantment_cards(cx, p, &cards, enchantment, prefs)
}

/// `CardSelectCmd.FromDeckForEnchantment(cards, enchantment, amount, prefs)`
pub fn from_deck_for_enchantment_cards(cx: &mut Cx, p: PlayerId, cards: &[CardUid], enchantment: EnchantmentId, prefs: Prefs) -> R<Vec<CardUid>> {
    assert!(
        cards.iter().all(|c| cx.card(*c).pile == PileType::Deck && card_cmd::can_enchant(cx.g, enchantment, *c)),
        "All cards must be in the player's deck and enchantable."
    );
    let mut sorted = cards.to_vec();
    let deck = &cx.player(p).deck;
    sorted.sort_by_key(|c| deck.iter().position(|d| d == c));
    if cards.len() as i32 <= prefs.min {
        return Ok(cards.to_vec());
    }
    if cx.is_dead(p.creature()) {
        return Ok(Vec::new());
    }
    ask(cx, p, SelectKind::DeckForEnchantment, &sorted, &prefs, None, PileType::Deck)
}

/// `CardSelectCmd.FromDeckForRemoval(player, prefs, filter)`
pub fn from_deck_for_removal(cx: &mut Cx, p: PlayerId, prefs: Prefs, filter: Filter) -> R<Vec<CardUid>> {
    let deck: Vec<CardUid> = cx.player(p).deck.clone();
    let mut list: Vec<CardUid> = deck.iter().copied().filter(|c| card::is_removable(cx.g, *c) && filter.is_none_or(|f| f(cx.g, *c))).collect();
    if cx.is_dead(p.creature()) {
        return Ok(Vec::new());
    }
    // OrderBy(curses first, then deck index); stable.
    list.sort_by_key(|c| if cx.card(*c).ty() != CardType::Curse { deck.iter().position(|d| d == c).map_or(0, |i| i as i64) } else { -999_999_999 });
    deck_generic_tail(cx, p, SelectKind::DeckForRemoval, list, prefs)
}

/// `CardSelectCmd.FromDeckGeneric(player, prefs, filter, sortingOrder)`
pub fn from_deck_generic(cx: &mut Cx, p: PlayerId, prefs: Prefs, filter: Filter, sort_key: Option<&dyn Fn(&Game, CardUid) -> i64>) -> R<Vec<CardUid>> {
    let mut list = apply_filter(cx.g, &cx.player(p).deck, filter);
    if cx.is_dead(p.creature()) {
        return Ok(Vec::new());
    }
    if let Some(k) = sort_key {
        list.sort_by_key(|c| k(cx.g, *c));
    }
    deck_generic_tail(cx, p, SelectKind::DeckGeneric, list, prefs)
}

fn deck_generic_tail(cx: &mut Cx, p: PlayerId, kind: SelectKind, list: Vec<CardUid>, prefs: Prefs) -> R<Vec<CardUid>> {
    if list.is_empty() {
        return Ok(list);
    }
    if !prefs.require_manual_confirmation && list.len() as i32 <= prefs.min {
        return Ok(list);
    }
    ask(cx, p, kind, &list, &prefs, None, PileType::Deck)
}

/// A plain indexed choice among `n` options (`RelicSelectCmd.FromChooseARelicScreen` and similar).
/// The request has nothing to show; use [`choose_index_of`] when the options are known things.
pub fn choose_index(cx: &mut Cx, p: PlayerId, kind: SelectKind, n: usize, can_skip: bool, source: Option<ModelRef>) -> R<Option<usize>> {
    choose_index_impl(cx, p, kind, n, Vec::new(), can_skip, source)
}

/// [`choose_index`] among `items`, which the request carries so a UI can show them
/// (`ChoiceItem::Relic` for a relic selection, `ChoiceItem::Text` for a labelled option, ...).
pub fn choose_index_of(cx: &mut Cx, p: PlayerId, kind: SelectKind, items: Vec<ChoiceItem>, can_skip: bool, source: Option<ModelRef>) -> R<Option<usize>> {
    choose_index_impl(cx, p, kind, items.len(), items, can_skip, source)
}

/// `RelicSelectCmd.FromChooseARelicScreen(player, relics)`: the index of the chosen relic.
pub fn choose_relic(cx: &mut Cx, p: PlayerId, relics: &[RelicId], can_skip: bool, source: Option<ModelRef>) -> R<Option<usize>> {
    choose_index_of(cx, p, SelectKind::ChooseARelic, relics.iter().map(|r| ChoiceItem::Relic(*r)).collect(), can_skip, source)
}

fn choose_index_impl(cx: &mut Cx, p: PlayerId, kind: SelectKind, n: usize, items: Vec<ChoiceItem>, can_skip: bool, source: Option<ModelRef>) -> R<Option<usize>> {
    if n == 0 {
        return Ok(None);
    }
    let req = ChoiceRequest {
        player: p,
        kind,
        cards: Vec::new(),
        option_count: n as u16,
        min: 1,
        max: 1,
        can_skip,
        source,
        prompt: Prompt::None,
        pile: PileType::None,
        groups: Vec::new(),
        items,
        page: None,
        board: None,
    };
    Ok(cx.choose(req)?.first().map(|i| *i as usize))
}
