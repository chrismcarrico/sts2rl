//! Merchant: `MerchantInventory`, the `Merchant*Entry` classes and `MerchantRoom`.

use serde::{Deserialize, Serialize};

use crate::cmd::{card_pile, card_select, player as player_cmd, relic as relic_cmd};
use crate::dispatch as hook;
use crate::dotnet::round::{round_half_even, round_half_even_f32};
use crate::dotnet::Dec;
use crate::exec::{ChoiceItem, ChoiceRequest, Cx, Prompt, SelectKind, R};
use crate::factory;
use crate::gen::*;
use crate::potion;
use crate::state::*;
use crate::types::*;

use super::odds;
use super::relic_bag;
use super::rewards;
use super::types::*;
use super::{room_info_for, with_rng};

/// What a merchant slot holds (`MerchantEntry` subclasses), as seen by hooks and agents.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ShopEntryInfo {
    Card { card: CardUid, colorless: bool, on_sale: bool },
    Relic(RelicId),
    Potion(PotionId),
    CardRemoval,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum CardSlotKind {
    Type(CardType),
    Rarity(CardRarity),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct CardEntry {
    pub kind: CardSlotKind,
    pub colorless: bool,
    pub card: Option<CardUid>,
    pub on_sale: bool,
    pub cost: i32,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Shop {
    pub character_cards: Vec<CardEntry>,
    pub colorless_cards: Vec<CardEntry>,
    pub relics: Vec<(Option<RelicId>, i32)>,
    pub potions: Vec<(Option<PotionId>, i32)>,
    pub removal_used: bool,
}

const COLORED_CARD_TYPES: [CardType; 5] = [CardType::Attack, CardType::Attack, CardType::Skill, CardType::Skill, CardType::Power];
const COLORLESS_CARD_RARITIES: [CardRarity; 2] = [CardRarity::Uncommon, CardRarity::Rare];

/// `RelicModel.MerchantCost`
pub fn relic_merchant_cost(id: RelicId) -> i32 {
    let d = id.def();
    if d.merchant_cost >= 0 {
        return d.merchant_cost;
    }
    match d.rarity {
        RelicRarity::Common => 175,
        RelicRarity::Uncommon => 225,
        RelicRarity::Rare => 275,
        RelicRarity::Shop => 200,
        RelicRarity::None => 1,
        _ => 999_999_999,
    }
}

fn card_base_cost(id: CardId) -> i32 {
    let mut num = match id.def().rarity {
        CardRarity::Rare => 150,
        CardRarity::Uncommon => 75,
        _ => 50,
    };
    if id.def().pool == Some(CardPoolId::ColorlessCardPool) {
        num = round_half_even_f32(num as f32 * 1.15f32) as i32;
    }
    num
}

/// `MerchantCardEntry.CalcCost()`
fn calc_card_cost(g: &mut Game, who: PlayerId, id: CardId, on_sale: bool) -> i32 {
    let roll = g.player_rng(who, PStream::Shops).next_float_range(0.95, 1.05);
    let mut cost = round_half_even_f32(card_base_cost(id) as f32 * roll) as i32;
    if on_sale {
        cost /= 2;
    }
    cost
}

/// `CardFactory.CreateForMerchant` (by type or by rarity).
fn create_card_for_merchant(cx: &mut Cx, who: PlayerId, pool: &[CardId], kind: CardSlotKind) -> R<CardUid> {
    let mut options: Vec<CardId> = pool.to_vec();
    hook::modify_merchant_card_pool(cx, who, &mut options)?;
    options.retain(|c| c.def().rarity != CardRarity::Basic && crate::factory::allowed_for_player_count(cx.g, *c));
    let items: Vec<CardId> = match kind {
        CardSlotKind::Type(ty) => {
            let rolled = odds::roll_card_rarity_without_changing_future_odds(cx.g, who, CardRarityOddsType::Shop);
            let rarity = hook::modify_merchant_card_rarity(cx.g, rolled);
            let rarity2 = factory::next_allowed_rarity(rarity, &|r| options.iter().any(|c| c.def().rarity == r && c.def().ty == ty));
            assert!(rarity2 != CardRarity::None, "Can't generate valid rarity for merchant card type {ty:?}");
            options.iter().copied().filter(|c| c.def().rarity == rarity2 && c.def().ty == ty).collect()
        }
        CardSlotKind::Rarity(r) => {
            let rarity = hook::modify_merchant_card_rarity(cx.g, r);
            options.iter().copied().filter(|c| c.def().rarity == rarity).collect()
        }
    };
    let id = cx.player_rng(who, PStream::Shops).next_item(&items).expect("no merchant card candidates");
    let card = super::create_card(cx.g, who, id);
    rewards::roll_for_upgrade(cx, card, Dec::from_i32(-999_999_999), RngSel::Player(who, PStream::Rewards));
    Ok(card)
}

fn shop(g: &Game, who: PlayerId) -> &Shop {
    g.run().shops.get(who.idx()).and_then(|s| s.as_ref()).expect("shop")
}
fn shop_mut(g: &mut Game, who: PlayerId) -> &mut Shop {
    g.run_mut().shops.get_mut(who.idx()).and_then(|s| s.as_mut()).expect("shop")
}

/// `MerchantCardEntry.Populate()` for slot `i` of the character or colorless row.
fn populate_card_entry(cx: &mut Cx, who: PlayerId, colorless: bool, i: usize) -> R {
    // Cards already offered anywhere in the inventory are excluded.
    let taken: Vec<CardId> =
        shop(cx.g, who).character_cards.iter().chain(shop(cx.g, who).colorless_cards.iter()).filter_map(|e| e.card).map(|c| cx.card(c).id).collect();
    let pool_id = if colorless { CardPoolId::ColorlessCardPool } else { cx.players[who.idx()].character.def().card_pool.expect("card pool") };
    // MP-APPROX: `MerchantCardEntry.Populate` isn't kept; the pool follows the player count like every
    // other `GetUnlockedCards(.., CardMultiplayerConstraint)` caller.
    let pool = crate::dotnet::linq::except(&factory::unlocked_cards_for(cx.g, pool_id), &taken);
    let (kind, on_sale) = {
        let e = if colorless { &shop(cx.g, who).colorless_cards[i] } else { &shop(cx.g, who).character_cards[i] };
        (e.kind, e.on_sale)
    };
    let card = create_card_for_merchant(cx, who, &pool, kind)?;
    let mut list = vec![card];
    hook::modify_merchant_card_creation_results(cx, who, &mut list)?;
    let card = list[0];
    let id = cx.card(card).id;
    let cost = calc_card_cost(cx.g, who, id, on_sale);
    let e = if colorless { &mut shop_mut(cx.g, who).colorless_cards[i] } else { &mut shop_mut(cx.g, who).character_cards[i] };
    e.card = Some(card);
    e.cost = cost;
    Ok(())
}

/// `MerchantRelicEntry.FillSlot(rarity, blacklist)` + `CalcCost`
fn fill_relic_slot(g: &mut Game, who: PlayerId, rarity: RelicRarity, blacklist: &[RelicId]) -> (RelicId, i32) {
    let relic = relic_bag::pull_next_relic_from_back(g, who, rarity, &|_, r| !blacklist.contains(&r) && r.def().allowed_in_shops);
    let roll = g.player_rng(who, PStream::Shops).next_float_range(0.85, 1.15);
    let cost = round_half_even((relic_merchant_cost(relic) as f32 * roll) as f64) as i32;
    (relic, cost)
}

fn potion_cost(g: &mut Game, who: PlayerId, id: PotionId) -> i32 {
    let base = match id.def().rarity {
        PotionRarity::Rare => 100,
        PotionRarity::Uncommon => 75,
        _ => 50,
    };
    let roll = g.player_rng(who, PStream::Shops).next_float_range(0.95, 1.05);
    round_half_even_f32(base as f32 * roll) as i32
}

/// `MerchantInventory.CreateForNormalMerchant(player)`
pub fn create_inventory(cx: &mut Cx, who: PlayerId) -> R {
    let n = cx.players.len();
    let shops = &mut cx.run_mut().shops;
    shops.resize_with(n, || None);
    shops[who.idx()] = Some(Shop { character_cards: Vec::new(), colorless_cards: Vec::new(), relics: Vec::new(), potions: Vec::new(), removal_used: false });
    // PopulateCharacterCardEntries
    let sale = cx.player_rng(who, PStream::Shops).next_int(COLORED_CARD_TYPES.len() as i32) as usize;
    for (i, ty) in COLORED_CARD_TYPES.iter().enumerate() {
        shop_mut(cx.g, who).character_cards.push(CardEntry { kind: CardSlotKind::Type(*ty), colorless: false, card: None, on_sale: false, cost: 0 });
        populate_card_entry(cx, who, false, i)?;
        if sale == i {
            // SetOnSale(): the price is rolled again, then halved.
            let id = cx.card(shop(cx.g, who).character_cards[i].card.expect("card")).id;
            let cost = calc_card_cost(cx.g, who, id, true);
            let e = &mut shop_mut(cx.g, who).character_cards[i];
            e.on_sale = true;
            e.cost = cost;
        }
    }
    // PopulateColorlessCardEntries
    for (i, rarity) in COLORLESS_CARD_RARITIES.iter().enumerate() {
        shop_mut(cx.g, who).colorless_cards.push(CardEntry { kind: CardSlotKind::Rarity(*rarity), colorless: true, card: None, on_sale: false, cost: 0 });
        populate_card_entry(cx, who, true, i)?;
    }
    // PopulateRelicEntries
    let rarities = [relic_bag::roll_relic_rarity_for_player(cx.g, who), relic_bag::roll_relic_rarity_for_player(cx.g, who), RelicRarity::Shop];
    for rarity in rarities {
        let (relic, cost) = fill_relic_slot(cx.g, who, rarity, &[]);
        shop_mut(cx.g, who).relics.push((Some(relic), cost));
    }
    // PopulatePotionEntries
    let potions = with_rng(cx.g, RngSel::Player(who, PStream::Shops), |g, r| relic_bag::create_random_potions(relic_bag::potion_options(g, who, &[]), 3, r));
    for p in potions.into_iter().flatten() {
        let cost = potion_cost(cx.g, who, p);
        shop_mut(cx.g, who).potions.push((Some(p), cost));
    }
    Ok(())
}

/// `MerchantCardRemovalEntry.CalcCost()`
pub fn removal_cost(g: &Game, who: PlayerId) -> i32 {
    let (base, inc) = if g.has_ascension(Ascension::Inflation) { (100, 50) } else { (75, 25) };
    base + inc * g.player(who).card_shop_removals_used
}

/// `MerchantEntry.Cost` (with `Hook.ModifyMerchantPrice`).
fn entry_cost(g: &Game, who: PlayerId, info: &ShopEntryInfo, base: i32) -> i32 {
    hook::modify_merchant_price(g, who, info, Dec::from_i32(base)).trunc_i32()
}

/// Every stocked entry with its current price, in display order.
pub fn entries(g: &Game, who: PlayerId) -> Vec<(ShopEntryInfo, i32)> {
    let s = shop(g, who);
    let mut out = Vec::new();
    for e in s.character_cards.iter().chain(s.colorless_cards.iter()) {
        if let Some(card) = e.card {
            let info = ShopEntryInfo::Card { card, colorless: e.colorless, on_sale: e.on_sale };
            out.push((info, entry_cost(g, who, &info, e.cost)));
        }
    }
    for (r, cost) in &s.relics {
        if let Some(r) = r {
            let info = ShopEntryInfo::Relic(*r);
            out.push((info, entry_cost(g, who, &info, *cost)));
        }
    }
    for (p, cost) in &s.potions {
        if let Some(p) = p {
            let info = ShopEntryInfo::Potion(*p);
            out.push((info, entry_cost(g, who, &info, *cost)));
        }
    }
    if !s.removal_used && hook::should_allow_merchant_card_removal(g) {
        let info = ShopEntryInfo::CardRemoval;
        out.push((info, entry_cost(g, who, &info, removal_cost(g, who))));
    }
    out
}

/// `MerchantEntry.OnTryPurchaseWrapper(inventory, ignoreCost, cancelable)` for an entry of the open
/// shop; `cost` is its current price (see [`entries`]).
pub fn purchase(cx: &mut Cx, who: PlayerId, info: ShopEntryInfo, cost: i32, ignore_cost: bool, cancelable: bool) -> R<bool> {
    purchase_listed(cx, who, info, cost, None, ignore_cost, cancelable)
}

/// [`purchase`] for the entry at index `listed` of [`entries`]. Two potion slots can hold the same
/// potion; the listing index says which one was bought.
pub fn purchase_listed(cx: &mut Cx, who: PlayerId, info: ShopEntryInfo, cost: i32, listed: Option<usize>, ignore_cost: bool, cancelable: bool) -> R<bool> {
    // Which of the stocked potion slots (in order) the listing index refers to.
    let potion_slot: Option<usize> = listed.and_then(|l| {
        let before = entries(cx.g, who).iter().take(l).filter(|(i, _)| matches!(i, ShopEntryInfo::Potion(_))).count();
        shop(cx.g, who).potions.iter().enumerate().filter(|(_, (p, _))| p.is_some()).map(|(i, _)| i).nth(before)
    });
    if cost > cx.players[who.idx()].gold && !ignore_cost {
        return Ok(false);
    }
    // `goldToSpend = ignoreCost ? 0 : Cost`
    let cost = if ignore_cost { 0 } else { cost };
    match info {
        ShopEntryInfo::Card { card, colorless, .. } => {
            if !card_pile::add_to(cx, card, PileType::Deck)?.success {
                return Ok(false);
            }
            if !ignore_cost {
                player_cmd::lose_gold(cx, who, Dec::from_i32(cost))?;
            }
            let (row_colorless, idx) = {
                let s = shop(cx.g, who);
                let row = if colorless { &s.colorless_cards } else { &s.character_cards };
                (colorless, row.iter().position(|e| e.card == Some(card)).expect("entry"))
            };
            if hook::should_refill_merchant_entry(cx.g, who, &info) {
                // RestockAfterPurchase
                {
                    let s = shop_mut(cx.g, who);
                    let e = if row_colorless { &mut s.colorless_cards[idx] } else { &mut s.character_cards[idx] };
                    // The purchased card stays in the entry while it is repopulated, so it is
                    // excluded from the new roll like every other card on offer.
                    e.on_sale = false;
                }
                populate_card_entry(cx, who, row_colorless, idx)?;
            } else {
                let s = shop_mut(cx.g, who);
                let e = if row_colorless { &mut s.colorless_cards[idx] } else { &mut s.character_cards[idx] };
                e.card = None;
            }
        }
        ShopEntryInfo::Relic(r) => {
            if !ignore_cost {
                player_cmd::lose_gold(cx, who, Dec::from_i32(cost))?;
            }
            relic_cmd::obtain(cx, who, r)?;
            let idx = shop(cx.g, who).relics.iter().position(|(x, _)| *x == Some(r)).expect("entry");
            if hook::should_refill_merchant_entry(cx.g, who, &info) {
                let blacklist: Vec<RelicId> = shop(cx.g, who).relics.iter().filter_map(|(x, _)| *x).collect();
                let rarity = relic_bag::roll_relic_rarity_for_player(cx.g, who);
                let (relic, c) = fill_relic_slot(cx.g, who, rarity, &blacklist);
                shop_mut(cx.g, who).relics[idx] = (Some(relic), c);
            } else {
                shop_mut(cx.g, who).relics[idx].0 = None;
            }
        }
        ShopEntryInfo::Potion(p) => {
            // `MerchantPotionEntry.OnTryPurchase` fails with a full belt (the player can discard a
            // potion from the belt on this screen first).
            if !potion::has_open_potion_slots(cx.g, who) {
                return Ok(false);
            }
            if !potion::try_to_procure(cx, who, p)? {
                return Ok(false);
            }
            if !ignore_cost {
                player_cmd::lose_gold(cx, who, Dec::from_i32(cost))?;
            }
            let idx = potion_slot
                .filter(|i| shop(cx.g, who).potions[*i].0 == Some(p))
                .or_else(|| shop(cx.g, who).potions.iter().position(|(x, _)| *x == Some(p)))
                .expect("entry");
            if hook::should_refill_merchant_entry(cx.g, who, &info) {
                let np = with_rng(cx.g, RngSel::Player(who, PStream::Shops), |g, r| relic_bag::create_random_potion_out_of_combat(g, who, r, &[]));
                match np {
                    Some(np) => {
                        let c = potion_cost(cx.g, who, np);
                        shop_mut(cx.g, who).potions[idx] = (Some(np), c);
                    }
                    None => shop_mut(cx.g, who).potions[idx].0 = None,
                }
            } else {
                shop_mut(cx.g, who).potions[idx].0 = None;
            }
        }
        ShopEntryInfo::CardRemoval => {
            // OneOffSynchronizer.DoMerchantCardRemoval
            let prefs = if cancelable { card_select::Prefs::remove(1).cancelable().with_manual_confirmation() } else { card_select::Prefs::remove(1) };
            let sel = card_select::from_deck_for_removal(cx, who, prefs, None)?;
            let Some(&card) = sel.first() else { return Ok(false) };
            if !ignore_cost {
                player_cmd::lose_gold(cx, who, Dec::from_i32(cost))?;
            }
            card_pile::remove_from_deck(cx, &[card])?;
            cx.player_mut(who).card_shop_removals_used += 1;
            shop_mut(cx.g, who).removal_used = true;
        }
    }
    hook::after_item_purchased(cx, who, &info, cost)?;
    // `UpdateEntries`: every remaining card entry re-runs the creation-result hook.
    for colorless in [false, true] {
        let n = if colorless { shop(cx.g, who).colorless_cards.len() } else { shop(cx.g, who).character_cards.len() };
        for i in 0..n {
            let card = if colorless { shop(cx.g, who).colorless_cards[i].card } else { shop(cx.g, who).character_cards[i].card };
            let Some(c) = card else { continue };
            let mut list = vec![c];
            hook::modify_merchant_card_creation_results(cx, who, &mut list)?;
            let s = shop_mut(cx.g, who);
            let e = if colorless { &mut s.colorless_cards[i] } else { &mut s.character_cards[i] };
            e.card = Some(list[0]);
        }
    }
    Ok(true)
}

/// `LordsParasol.PurchaseEverything(inventory)`: every stocked card, relic and potion entry is
/// bought at no cost, then the card removal (not cancelable).
pub fn purchase_everything(cx: &mut Cx, who: PlayerId) -> R {
    if cx.run().shops.get(who.idx()).is_none_or(|s| s.is_none()) {
        return Ok(());
    }
    let list = entries(cx.g, who);
    for (info, cost) in list.iter().filter(|(i, _)| !matches!(i, ShopEntryInfo::CardRemoval)) {
        purchase(cx, who, *info, *cost, true, true)?;
    }
    if let Some((info, cost)) = entries(cx.g, who).into_iter().find(|(i, _)| matches!(i, ShopEntryInfo::CardRemoval)) {
        purchase(cx, who, info, cost, true, false)?;
    }
    Ok(())
}

/// `MerchantRoom.EnterInternal`: every player's inventory, the room-entered hook, then each
/// player shops in turn.
// MP-APPROX: the players shop one after another in slot order (the original lets them browse at
// the same time).
pub fn visit(cx: &mut Cx) -> R {
    for who in cx.player_ids() {
        if cx.is_alive(who.creature()) {
            create_inventory(cx, who)?;
        }
    }
    let room = room_info_for(RoomType::Shop);
    hook::after_room_entered(cx, &room)?;
    // MP-APPROX: a player who died outside combat (an event's HP cost) does not shop, as they do not
    // take part in events or map votes.
    for who in cx.player_ids() {
        if cx.is_alive(who.creature()) {
            browse(cx, who)?;
        }
    }
    cx.run_mut().shops.clear();
    Ok(())
}

/// Whether player `who` can buy `info` at `cost` right now: they have the gold, and a potion has a
/// free belt slot and may be obtained (`MerchantPotionEntry.OnTryPurchase` fails otherwise). An
/// entry that cannot be bought is listed but is not a legal pick.
pub fn can_buy(g: &Game, who: PlayerId, info: &ShopEntryInfo, cost: i32) -> bool {
    if cost > g.player(who).gold {
        return false;
    }
    match info {
        ShopEntryInfo::Potion(p) => potion::has_open_potion_slots(g, who) && hook::should_procure_potion(g, who, *p),
        _ => true,
    }
}

/// The shop loop: buy entries until the player leaves.
pub fn browse(cx: &mut Cx, who: PlayerId) -> R {
    loop {
        let list = entries(cx.g, who);
        let req = ChoiceRequest {
            player: who,
            kind: SelectKind::Shop,
            cards: Vec::new(),
            option_count: list.len() as u16,
            min: 1,
            max: 1,
            can_skip: true,
            source: None,
            prompt: Prompt::None,
            pile: PileType::None,
            groups: Vec::new(),
            items: list.iter().map(|(info, cost)| ChoiceItem::ShopEntry { entry: *info, cost: *cost, affordable: can_buy(cx.g, who, info, *cost) }).collect(),
            page: None,
            board: None,
        };
        let Some(&pick) = cx.choose(req)?.first() else { break };
        let (info, cost) = list[pick as usize];
        purchase_listed(cx, who, info, cost, Some(pick as usize), false, true)?;
        if cx.lost {
            break;
        }
    }
    Ok(())
}
