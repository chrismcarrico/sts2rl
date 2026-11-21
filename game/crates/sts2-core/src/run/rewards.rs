//! Port of `RewardsSet`, the `Reward` classes, `RewardsCmd` and the reward half of `CardFactory`.

use crate::card;
use crate::cmd::{card as card_cmd, card_pile, card_select, player as player_cmd, relic as relic_cmd};
use crate::dispatch as hook;
use crate::dotnet::{Dec, Rng};
use crate::exec::{ChoiceItem, ChoiceRequest, Cx, Prompt, SelectKind, R};
use crate::factory;
use crate::gen::*;
use crate::hooks::RoomInfo;
use crate::potion;
use crate::state::*;
use crate::types::*;

use super::odds;
use super::relic_bag;
use super::types::*;
use super::with_rng;

impl CardCreationOptions {
    /// `new CardCreationOptions(cardPools, source, rarityOdds, filter)`
    pub fn pools(card_pools: Vec<CardPoolId>, source: CardCreationSource, rarity_odds: CardRarityOddsType, filter: CardFilter) -> Self {
        CardCreationOptions { card_pools, filter, custom_pool: None, source, rarity_odds, flags: CardCreationFlags::empty(), rng_override: None }
    }
    /// `new CardCreationOptions(customCardPool, source, rarityOdds)`
    pub fn custom(pool: Vec<CardId>, source: CardCreationSource, rarity_odds: CardRarityOddsType) -> Self {
        CardCreationOptions { card_pools: Vec::new(), filter: CardFilter::None, custom_pool: Some(pool), source, rarity_odds, flags: CardCreationFlags::empty(), rng_override: None }
    }
    /// `CardCreationOptions.ForRoom(player, roomType)`
    pub fn for_room(g: &Game, who: PlayerId, room_type: RoomType) -> Self {
        let source = match room_type {
            RoomType::Monster | RoomType::Elite | RoomType::Boss => CardCreationSource::Encounter,
            RoomType::Shop => CardCreationSource::Shop,
            RoomType::Event => panic!("ForRoom should not be used in event rooms"),
            _ => CardCreationSource::Other,
        };
        let odds = match room_type {
            RoomType::Elite => CardRarityOddsType::EliteEncounter,
            RoomType::Boss => CardRarityOddsType::BossEncounter,
            RoomType::Shop => CardRarityOddsType::Shop,
            _ => CardRarityOddsType::RegularEncounter,
        };
        Self::pools(vec![g.players[who.idx()].character.def().card_pool.expect("card pool")], source, odds, CardFilter::None)
    }
    /// `ForNonCombatWithDefaultOdds(cardPools, filter)`
    pub fn for_non_combat_with_default_odds(card_pools: Vec<CardPoolId>, filter: CardFilter) -> Self {
        Self::pools(card_pools, CardCreationSource::Other, CardRarityOddsType::RegularEncounter, filter).with_flags(CardCreationFlags::NO_UPGRADE_ROLL)
    }
    /// `ForNonCombatWithDefaultOdds(customCardPool)`
    pub fn for_non_combat_with_default_odds_custom(pool: Vec<CardId>) -> Self {
        Self::custom(pool, CardCreationSource::Other, CardRarityOddsType::RegularEncounter).with_flags(CardCreationFlags::NO_UPGRADE_ROLL)
    }
    /// `ForNonCombatWithUniformOdds(cardPools, filter)`
    pub fn for_non_combat_with_uniform_odds(card_pools: Vec<CardPoolId>, filter: CardFilter) -> Self {
        Self::pools(card_pools, CardCreationSource::Other, CardRarityOddsType::Uniform, filter).with_flags(CardCreationFlags::NO_UPGRADE_ROLL)
    }
    pub fn with_flags(mut self, f: CardCreationFlags) -> Self {
        self.flags |= f;
        self
    }
    pub fn with_rng_override(mut self, rng: RngSel) -> Self {
        self.rng_override = Some(rng);
        self
    }
    /// `WithCustomPool(customPool, rarityOdds)`
    pub fn with_custom_pool(mut self, pool: Vec<CardId>, rarity_odds: Option<CardRarityOddsType>) -> Self {
        self.custom_pool = Some(pool);
        self.card_pools.clear();
        if let Some(r) = rarity_odds {
            self.rarity_odds = r;
        }
        self
    }
    /// `WithCardPools(pools, filter)`
    pub fn with_card_pools(mut self, pools: Vec<CardPoolId>, filter: CardFilter) -> Self {
        self.card_pools = pools;
        self.filter = filter;
        self.custom_pool = None;
        self
    }

    /// `GetPossibleCards(player)` in single player.
    pub fn possible_cards(&self) -> Vec<CardId> {
        if self.card_pools.is_empty() {
            return self.custom_pool.clone().expect("neither the pool nor custom pool were set");
        }
        self.card_pools.iter().flat_map(|p| factory::unlocked_cards(*p)).filter(|c| self.filter.accepts(*c)).collect()
    }

    /// `GetPossibleCards(player)` for this game's number of players.
    pub fn possible_cards_for(&self, g: &Game) -> Vec<CardId> {
        if self.card_pools.is_empty() {
            return self.custom_pool.clone().expect("neither the pool nor custom pool were set");
        }
        self.card_pools.iter().flat_map(|p| factory::unlocked_cards_for(g, *p)).filter(|c| self.filter.accepts(*c)).collect()
    }
}

impl CardFilter {
    pub fn accepts(&self, c: CardId) -> bool {
        let d = c.def();
        match self {
            CardFilter::None => true,
            CardFilter::Type(t) => d.ty == *t,
            CardFilter::Rarity(r) => d.rarity == *r,
            CardFilter::NotRarity(r) => d.rarity != *r,
            CardFilter::TypeAndRarity(t, r) => d.ty == *t && d.rarity == *r,
            CardFilter::Custom(i) => (super::card_filter_fn(*i))(c),
        }
    }
}

/// `CardFactory.RollForUpgrade(player, card, baseChance, rng)`
pub fn roll_for_upgrade(cx: &mut Cx, c: CardUid, base_chance: Dec, rng: RngSel) {
    let num = Dec::from_f32(with_rng(cx.g, rng, |_, r| r.next_float(1.0)));
    if cx.card(c).is_upgradable() {
        let mut odds = base_chance;
        if cx.card(c).rarity() != CardRarity::Rare {
            let scaling = if cx.has_ascension(Ascension::Scarcity) { crate::dec!(0.125) } else { crate::dec!(0.25) };
            odds += Dec::from_i32(cx.act_index) * scaling;
        }
        odds = hook::modify_card_reward_upgrade_odds(cx.g, c, odds);
        if num <= odds {
            card_cmd::upgrade(cx.g, c);
        }
    }
}

/// `CardFactory.RollForRarity`
fn roll_for_rarity(g: &mut Game, who: PlayerId, method: CardRarityOddsType, source: CardCreationSource, allowed: &[CardRarity], force_change: bool) -> CardRarity {
    let change = force_change
        || (source == CardCreationSource::Encounter
            && matches!(method, CardRarityOddsType::RegularEncounter | CardRarityOddsType::EliteEncounter | CardRarityOddsType::BossEncounter));
    let rarity = if change { odds::roll_card_rarity(g, who, method) } else { odds::roll_card_rarity_with_base_odds(g, who, method) };
    factory::next_allowed_rarity(rarity, &|r| allowed.contains(&r))
}

/// `CardFactory.CreateForReward(player, blacklist, options)` (one card).
fn create_one_for_reward(cx: &mut Cx, who: PlayerId, blacklist: &[CardId], options: &mut CardCreationOptions) -> R<CardUid> {
    // The C# hook listeners mutate the caller's options object in place (`WithCardPools`, `WithFlags`),
    // so the changes are seen by later cards and by `TryModifyCardRewardOptions`.
    hook::modify_card_reward_creation_options(cx, who, options)?;
    // `GetPossibleCards(player).Except(blacklist)`: distinct, first-occurrence order.
    let pool = crate::dotnet::linq::except(&options.possible_cards_for(cx.g), blacklist);
    let pool: Vec<CardId> = pool.into_iter().filter(|c| crate::factory::allowed_for_player_count(cx.g, *c)).collect();
    let items: Vec<CardId> = if options.rarity_odds == CardRarityOddsType::Uniform {
        pool.iter().copied().filter(|c| !matches!(c.def().rarity, CardRarity::Basic | CardRarity::Ancient)).collect()
    } else {
        let mut allowed: Vec<CardRarity> = Vec::new();
        for c in &pool {
            if !allowed.contains(&c.def().rarity) {
                allowed.push(c.def().rarity);
            }
        }
        let selected = roll_for_rarity(cx.g, who, options.rarity_odds, options.source, &allowed, options.flags.contains(CardCreationFlags::FORCE_RARITY_ODDS_CHANGE));
        assert!(selected != CardRarity::None, "Tried to create a card for a reward, but we couldn't generate a valid rarity!");
        pool.iter().copied().filter(|c| c.def().rarity == selected).collect()
    };
    let rng = options.rng_override.unwrap_or(RngSel::Player(who, PStream::Rewards));
    let id = with_rng(cx.g, rng, |_, r| r.next_item(&items)).expect("Tried to create a card for a reward, but we couldn't generate a valid card!");
    Ok(super::create_card(cx.g, who, id))
}

/// `CardFactory.CreateForReward(player, cardCount, options)`
pub fn create_for_reward(cx: &mut Cx, who: PlayerId, count: usize, options: &CardCreationOptions) -> R<Vec<CardUid>> {
    let mut options = options.clone();
    create_for_reward_mut(cx, who, count, &mut options)
}

/// [`create_for_reward`] on the caller's options object, which hook listeners may modify.
pub fn create_for_reward_mut(cx: &mut Cx, who: PlayerId, count: usize, options: &mut CardCreationOptions) -> R<Vec<CardUid>> {
    let mut blacklist: Vec<CardId> = Vec::new();
    let mut cards: Vec<CardUid> = Vec::new();
    for _ in 0..count {
        let c = create_one_for_reward(cx, who, &blacklist, options)?;
        blacklist.push(cx.card(c).id);
        cards.push(c);
        if !options.flags.contains(CardCreationFlags::NO_UPGRADE_ROLL) {
            let rng = options.rng_override.unwrap_or(RngSel::Player(who, PStream::Rewards));
            roll_for_upgrade(cx, c, Dec::ZERO, rng);
        }
    }
    if !options.flags.contains(CardCreationFlags::NO_MODIFY_HOOKS) {
        let mods = hook::try_modify_card_reward_options(cx, who, &mut cards, options)?;
        hook::after_modifying_card_reward_options(cx, &mods)?;
    }
    Ok(cards)
}

impl Reward {
    /// `new GoldReward(min, max, player)`
    pub fn gold_range(min: i32, max: i32) -> Reward {
        Reward::Gold { min, max, amount: None, stolen_back: false, rng: None }
    }
    /// `new GoldReward(amount, player)`
    pub fn gold(amount: i32) -> Reward {
        Reward::Gold { min: amount, max: amount, amount: Some(amount), stolen_back: false, rng: None }
    }
    /// `new PotionReward(player)`
    pub fn random_potion() -> Reward {
        Reward::Potion { potion: None, rng: None }
    }
    /// `new PotionReward(potion, player)`
    pub fn potion(p: PotionId) -> Reward {
        Reward::Potion { potion: Some(p), rng: None }
    }
    /// `new RelicReward(player)`
    pub fn random_relic() -> Reward {
        Reward::Relic { rarity: RelicRarity::None, relic: None, rng: None }
    }
    /// `new RelicReward(rarity, player)`
    pub fn relic_of_rarity(rarity: RelicRarity) -> Reward {
        Reward::Relic { rarity, relic: None, rng: None }
    }
    /// `new RelicReward(relic, player)`
    pub fn relic(r: RelicId) -> Reward {
        Reward::Relic { rarity: RelicRarity::None, relic: Some(r), rng: None }
    }
    /// `new CardReward(options, cardCount, player)`
    pub fn cards(options: CardCreationOptions, count: usize) -> Reward {
        let o = options.with_flags(CardCreationFlags::IS_CARD_REWARD);
        Reward::Card(CardReward { reroll_options: o.clone(), options: o, option_count: count, cards: Vec::new(), manually_set: false, rerolled: false, can_reroll: false, can_skip: true, upgrade_after_generated: false, was_opened: false })
    }
    /// `new CardReward(cardsToOffer, source, player, rerollOptions)`
    pub fn specific_cards(cards: Vec<CardUid>, source: CardCreationSource, reroll_options: CardCreationOptions) -> Reward {
        let options = CardCreationOptions::custom(Vec::new(), source, CardRarityOddsType::Uniform).with_flags(
            CardCreationFlags::NO_CARD_POOL_MODIFICATIONS | CardCreationFlags::NO_CARD_MODEL_MODIFICATIONS | CardCreationFlags::IS_CARD_REWARD,
        );
        Reward::Card(CardReward { options, reroll_options, option_count: cards.len(), cards, manually_set: true, rerolled: false, can_reroll: false, can_skip: true, upgrade_after_generated: false, was_opened: false })
    }
    /// `reward.AfterGenerated += UpgradeCardsInReward` (a card reward whose cards are upgraded
    /// whenever they are generated, rerolls included).
    pub fn upgrading_after_generated(mut self) -> Reward {
        if let Reward::Card(c) = &mut self {
            c.upgrade_after_generated = true;
        }
        self
    }
    /// `reward.SetRng(rng)`
    pub fn with_rng(mut self, sel: RngSel) -> Reward {
        match &mut self {
            Reward::Gold { rng, .. } | Reward::Potion { rng, .. } | Reward::Relic { rng, .. } => *rng = Some(sel),
            Reward::Card(c) => {
                c.options.rng_override = Some(sel);
            }
            _ => {}
        }
        self
    }

    /// `RewardsSetIndex`
    pub fn set_index(&self) -> i32 {
        match self {
            Reward::Gold { .. } => 1,
            Reward::Potion { .. } => 2,
            Reward::Relic { .. } => 3,
            Reward::SpecialCard { .. } => 4,
            Reward::Card(_) => 5,
            Reward::CardRemoval => 7,
            Reward::Linked(v) => v.iter().map(|r| r.set_index()).max().unwrap_or(0),
        }
    }

    /// `IsPopulated`
    pub fn is_populated(&self) -> bool {
        match self {
            Reward::Gold { amount, .. } => amount.is_some(),
            Reward::Potion { potion, .. } => potion.is_some(),
            Reward::Relic { relic, .. } => relic.is_some(),
            Reward::Card(c) => !c.cards.is_empty(),
            Reward::SpecialCard { .. } | Reward::CardRemoval => true,
            Reward::Linked(v) => v.iter().all(|r| r.is_populated()),
        }
    }
}

/// `Reward.Populate()`
pub fn populate(cx: &mut Cx, who: PlayerId, reward: &mut Reward) -> R {
    match reward {
        Reward::Gold { min, max, amount, rng, .. } => {
            let sel = rng.unwrap_or(RngSel::Player(who, PStream::Rewards));
            let (lo, hi) = (*min, *max);
            *amount = Some(with_rng(cx.g, sel, |_, r| r.next_int_range(lo, hi + 1)));
        }
        Reward::Potion { potion, rng } => {
            if potion.is_none() {
                let sel = rng.unwrap_or(RngSel::Player(who, PStream::Rewards));
                *potion = with_rng(cx.g, sel, |g, r| relic_bag::create_random_potion_out_of_combat(g, who, r, &[]));
            }
        }
        Reward::Relic { rarity, relic, rng } => {
            if relic.is_none() {
                *relic = Some(if *rarity == RelicRarity::None {
                    let rar = match rng {
                        Some(sel) => with_rng(cx.g, *sel, |_, r| relic_bag::roll_relic_rarity(r)),
                        None => relic_bag::roll_relic_rarity_for_player(cx.g, who),
                    };
                    relic_bag::pull_next_relic_from_front_rarity(cx.g, who, rar)
                } else {
                    relic_bag::pull_next_relic_from_front_rarity(cx.g, who, *rarity)
                });
            }
        }
        Reward::Card(c) => populate_card_reward(cx, who, c)?,
        Reward::SpecialCard { .. } | Reward::CardRemoval => {}
        Reward::Linked(v) => {
            for r in v.iter_mut() {
                populate(cx, who, r)?;
            }
        }
    }
    Ok(())
}

/// `CardReward.Populate()`
fn populate_card_reward(cx: &mut Cx, who: PlayerId, c: &mut CardReward) -> R {
    let options = if c.rerolled { c.reroll_options.clone() } else { c.options.clone() };
    if c.manually_set && !c.rerolled {
        let mods = hook::try_modify_card_reward_options(cx, who, &mut c.cards, &options)?;
        hook::after_modifying_card_reward_options(cx, &mods)?;
    } else if c.cards.is_empty() {
        let mut options = options;
        c.cards = create_for_reward_mut(cx, who, c.option_count, &mut options)?;
        if c.rerolled {
            c.reroll_options = options;
        } else {
            c.options = options;
        }
        // `AfterGenerated?.Invoke()`
        if c.upgrade_after_generated {
            for card in c.cards.clone() {
                card_cmd::upgrade(cx.g, card);
            }
        }
    }
    Ok(())
}

/// `EncounterModel.MinGoldReward` / `MaxGoldReward`
pub fn encounter_gold_range(g: &Game, room_type: RoomType, encounter: Option<EncounterId>) -> (i32, i32) {
    if let Some(r) = encounter.and_then(|e| crate::registry::encounter_b(e).gold_reward_range(g)) {
        return r;
    }
    let (mut lo, mut hi): (f64, f64) = match room_type {
        RoomType::Monster => (10.0, 20.0),
        RoomType::Elite => (35.0, 45.0),
        RoomType::Boss => (100.0, 100.0),
        _ => (0.0, 0.0),
    };
    if g.has_ascension(Ascension::Poverty) {
        lo *= 0.75;
        hi *= 0.75;
    }
    (lo as i32, hi as i32)
}

/// `RewardsSet.GenerateRewardsFor(player, room)` for a combat room.
fn generate_rewards_for_combat(g: &mut Game, who: PlayerId, room_type: RoomType, encounter: Option<EncounterId>, gold_proportion: f32) -> Vec<Reward> {
    let mut list = Vec::new();
    let (lo, hi) = encounter_gold_range(g, room_type, encounter);
    match room_type {
        RoomType::Monster => {
            if gold_proportion > 0.0 {
                let r = |v: i32| crate::dotnet::round::round_half_even((v as f32 * gold_proportion) as f64) as i32;
                list.push(Reward::gold_range(r(lo), r(hi)));
            }
            if odds::roll_potion_reward(g, who, room_type) {
                list.push(Reward::random_potion());
            }
            list.push(Reward::cards(CardCreationOptions::for_room(g, who, room_type), 3));
        }
        RoomType::Elite => {
            list.push(Reward::gold_range(lo, hi));
            if odds::roll_potion_reward(g, who, room_type) {
                list.push(Reward::random_potion());
            }
            list.push(Reward::cards(CardCreationOptions::for_room(g, who, room_type), 3));
            list.push(Reward::random_relic());
        }
        RoomType::Boss => {
            list.push(Reward::gold_range(lo, hi));
            if odds::roll_potion_reward(g, who, room_type) {
                list.push(Reward::random_potion());
            }
            list.push(Reward::cards(CardCreationOptions::for_room(g, who, room_type), 3));
        }
        _ => {}
    }
    list
}

/// `RewardsSet.GenerateWithoutOffering()`
pub fn generate(cx: &mut Cx, who: PlayerId, mut rewards: Vec<Reward>, room: Option<&RoomInfo>) -> R<Vec<Reward>> {
    let before = rewards.len();
    for r in rewards.iter_mut() {
        populate(cx, who, r)?;
    }
    let originals: Vec<Reward> = rewards.clone();
    let mods = hook::modify_rewards(cx, who, &mut rewards, room)?;
    let _ = before;
    for r in rewards.iter_mut() {
        if !originals.contains(r) && !r.is_populated() {
            populate(cx, who, r)?;
        }
    }
    hook::after_modifying_rewards(cx, &mods)?;
    // `List.Sort(Comparison)` by RewardsSetIndex (introsort; insertion sort at these sizes).
    crate::dotnet::introsort::sort_by(&mut rewards, |a, b| a.set_index().cmp(&b.set_index()));
    Ok(rewards)
}

/// `RewardsCmd.OfferForRoomEnd(player, room)` for a finished combat.
pub fn offer_for_combat_room_end(cx: &mut Cx, who: PlayerId, room: &RoomInfo, gives_rewards: bool, gold_proportion: f32, extra: Vec<Reward>) -> R {
    if cx.is_dead(who.creature()) {
        return Ok(());
    }
    // An encounter that gives no rewards proceeds without creating a rewards set at all
    // (no `ModifyRewards` hooks run).
    if !gives_rewards {
        return Ok(());
    }
    let mut rewards = Vec::new();
    let last_act = cx.act_index >= cx.run().acts.len() as i32 - 1;
    // `GenerateRewardsFor` returns early for the last act's boss, before the extra rewards are appended.
    if !(room.room_type == RoomType::Boss && last_act) {
        rewards = generate_rewards_for_combat(cx.g, who, room.room_type, room.encounter, gold_proportion);
        rewards.extend(extra);
    }
    let rewards = generate(cx, who, rewards, Some(room))?;
    offer_generated(cx, who, rewards, false)
}

/// `new RewardsSet(player).WithCustomRewards(rewards).WithSkippingDisallowed().Offer()`
pub fn offer_custom_unskippable(cx: &mut Cx, who: PlayerId, rewards: Vec<Reward>) -> R {
    if cx.is_dead(who.creature()) {
        return Ok(());
    }
    let rewards = generate(cx, who, rewards, None)?;
    if rewards.is_empty() {
        return Ok(());
    }
    offer_generated(cx, who, rewards, true)
}

/// Offers rewards that have already been generated (`RewardsSet.Offer()` after `GenerateWithoutOffering()`).
pub fn offer_already_generated(cx: &mut Cx, who: PlayerId, rewards: Vec<Reward>) -> R {
    if cx.is_dead(who.creature()) || rewards.is_empty() {
        return Ok(());
    }
    offer_generated(cx, who, rewards, false)
}

/// A wax relic reward: `relic.IsWax = true; new RelicReward(relic, player)`.
pub fn wax_relic_reward(g: &mut Game, relic: RelicId) -> Reward {
    g.run_mut().wax_reward_relics.push(relic);
    Reward::relic(relic)
}

/// `RewardsCmd.OfferCustom(player, rewards)`
pub fn offer_custom(cx: &mut Cx, who: PlayerId, rewards: Vec<Reward>) -> R {
    if cx.is_dead(who.creature()) {
        return Ok(());
    }
    let rewards = generate(cx, who, rewards, None)?;
    if rewards.is_empty() {
        return Ok(());
    }
    offer_generated(cx, who, rewards, false)
}

fn reward_item(r: &Reward) -> ChoiceItem {
    match r {
        Reward::Gold { amount, .. } => ChoiceItem::Gold(amount.unwrap_or(0)),
        Reward::Potion { potion, .. } => ChoiceItem::Potion(potion.unwrap_or(PotionId::ALL[0])),
        Reward::Relic { relic, .. } => ChoiceItem::Relic(relic.unwrap_or(RelicId::Circlet)),
        Reward::Card(c) => ChoiceItem::CardPack(c.cards.clone()),
        Reward::SpecialCard { card } => ChoiceItem::Card(*card),
        Reward::CardRemoval => ChoiceItem::RemoveCard,
        Reward::Linked(_) => ChoiceItem::Linked,
    }
}

/// The rewards screen: the player takes rewards in any order, then proceeds.
fn offer_generated(cx: &mut Cx, who: PlayerId, mut rewards: Vec<Reward>, disallow_skipping: bool) -> R {
    loop {
        // Flatten linked sets: each sub-reward is individually selectable.
        let mut flat: Vec<(usize, Option<usize>)> = Vec::new();
        let mut items: Vec<ChoiceItem> = Vec::new();
        for (i, r) in rewards.iter().enumerate() {
            match r {
                Reward::Linked(v) => {
                    for (j, sub) in v.iter().enumerate() {
                        flat.push((i, Some(j)));
                        items.push(reward_item(sub));
                    }
                }
                _ => {
                    flat.push((i, None));
                    items.push(reward_item(r));
                }
            }
        }
        if flat.is_empty() {
            break;
        }
        cx.run_mut().offered_rewards = rewards.clone();
        let can_proceed = !disallow_skipping;
        let req = ChoiceRequest {
            player: who,
            kind: SelectKind::Rewards,
            cards: Vec::new(),
            option_count: items.len() as u16,
            min: 1,
            max: 1,
            can_skip: can_proceed,
            source: None,
            prompt: Prompt::None,
            pile: PileType::None,
            groups: Vec::new(),
            items,
            page: None,
            board: None,
        };
        let picks = cx.choose(req)?;
        let Some(&pick) = picks.first() else { break };
        let (i, sub) = flat[pick as usize];
        let relics_before: Vec<RelicRef> = cx.players[who.idx()].relics.iter().map(|r| r.uid).collect();
        let taken = match sub {
            None => {
                let mut r = rewards[i].clone();
                let ok = select_reward(cx, who, &mut r)?;
                rewards[i] = r;
                if ok {
                    let r = rewards.remove(i);
                    hook::after_reward_taken(cx, &r)?;
                }
                ok
            }
            Some(j) => {
                let Reward::Linked(v) = &rewards[i] else { unreachable!() };
                let mut r = v[j].clone();
                let ok = select_reward(cx, who, &mut r)?;
                if ok {
                    hook::after_reward_taken(cx, &r)?;
                }
                // The whole linked set goes away once one of its rewards has been selected.
                rewards.remove(i);
                ok
            }
        };
        let _ = taken;
        // `CardReward.OnRelicObtained`: card rewards still on offer let each newly obtained relic
        // modify their cards (rewards built from a fixed card list do not subscribe).
        let new_relics: Vec<RelicRef> = cx.players[who.idx()].relics.iter().map(|r| r.uid).filter(|u| !relics_before.contains(u)).collect();
        for relic in new_relics {
            for r in rewards.iter_mut() {
                if let Reward::Card(c) = r {
                    // The reward unsubscribes at the end of its first `OnSelect`, completed or not.
                    if !c.manually_set && !c.was_opened {
                        let options = c.options.clone();
                        hook::relic_modify_offered_card_reward(cx, who, relic, &mut c.cards, &options)?;
                    }
                }
            }
        }
        if cx.is_dead(who.creature()) {
            break;
        }
    }
    cx.run_mut().offered_rewards.clear();
    Ok(())
}

/// `Reward.OnSelect()`: returns whether the reward was claimed.
fn select_reward(cx: &mut Cx, who: PlayerId, reward: &mut Reward) -> R<bool> {
    match reward {
        Reward::Gold { amount, .. } => {
            player_cmd::gain_gold(cx, who, Dec::from_i32(amount.unwrap_or(0)))?;
            Ok(true)
        }
        Reward::Potion { potion, .. } => {
            let Some(p) = *potion else { return Ok(true) };
            if !hook::should_procure_potion(cx.g, who, p) {
                // Not allowed: the reward is consumed.
                return Ok(true);
            }
            if !potion::has_open_potion_slots(cx.g, who) && !make_room_for_potion(cx, who)? {
                return Ok(false);
            }
            potion::try_to_procure(cx, who, p)?;
            Ok(true)
        }
        Reward::Relic { relic, .. } => {
            if let Some(r) = *relic {
                let wax = cx.run().wax_reward_relics.iter().position(|x| *x == r);
                match wax {
                    Some(i) => {
                        cx.run_mut().wax_reward_relics.remove(i);
                        relic_cmd::obtain_wax(cx, who, r)?;
                    }
                    None => {
                        relic_cmd::obtain(cx, who, r)?;
                    }
                }
            }
            Ok(true)
        }
        Reward::Card(c) => select_card_reward(cx, who, c),
        Reward::SpecialCard { card } => {
            card_pile::add_to(cx, *card, PileType::Deck)?;
            Ok(true)
        }
        Reward::CardRemoval => {
            let prefs = card_select::Prefs::remove(1).cancelable().with_manual_confirmation();
            let sel = card_select::from_deck_for_removal(cx, who, prefs, None)?;
            match sel.first() {
                Some(&c) => {
                    card_pile::remove_from_deck(cx, &[c])?;
                    Ok(true)
                }
                None => Ok(false),
            }
        }
        Reward::Linked(_) => Ok(true),
    }
}

/// `CardRewardAlternative.Generate(cardReward)`
fn card_reward_alternatives(cx: &mut Cx, who: PlayerId, c: &CardReward) -> R<Vec<CardRewardAlt>> {
    let mut list = Vec::new();
    if c.can_skip {
        list.push(CardRewardAlt::Skip);
    }
    if c.can_reroll {
        list.push(CardRewardAlt::Reroll);
    }
    hook::modify_card_reward_alternatives(cx, who, c, &mut list)?;
    assert!(list.len() <= 2, "More than 2 card reward alternatives are not supported.");
    Ok(list)
}

/// `CardReward.OnSelect()`: the card selection screen. Returns whether the reward is complete.
fn select_card_reward(cx: &mut Cx, who: PlayerId, c: &mut CardReward) -> R<bool> {
    let r = select_card_reward_inner(cx, who, c);
    c.was_opened = true;
    r
}

fn select_card_reward_inner(cx: &mut Cx, who: PlayerId, c: &mut CardReward) -> R<bool> {
    let mut reward_complete = false;
    let mut alts = card_reward_alternatives(cx, who, c)?;
    loop {
        let mut items: Vec<ChoiceItem> = c.cards.iter().map(|u| ChoiceItem::Card(*u)).collect();
        for a in &alts {
            items.push(ChoiceItem::CardRewardAlt(*a));
        }
        let req = ChoiceRequest {
            player: who,
            kind: SelectKind::CardReward,
            cards: c.cards.clone(),
            option_count: items.len() as u16,
            min: 1,
            max: 1,
            can_skip: false,
            source: None,
            prompt: Prompt::None,
            pile: PileType::None,
            groups: Vec::new(),
            items,
            page: None,
            board: None,
        };
        let pick = cx.choose(req)?.first().copied().map(|p| p as usize);
        let Some(num) = pick else {
            // Closing the screen: neither complete nor consumed.
            return Ok(false);
        };
        let end_selection;
        if num < c.cards.len() {
            let obtained = c.cards[num];
            reward_complete = true;
            end_selection = !hook::should_allow_selecting_more_card_rewards(cx.g);
            let r = card_pile::add_to(cx, obtained, PileType::Deck)?;
            if r.success {
                c.cards.retain(|x| *x != obtained);
            }
        } else {
            let alt = alts[num - c.cards.len()];
            match alt {
                CardRewardAlt::Skip => {
                    reward_complete = false;
                    end_selection = true;
                }
                CardRewardAlt::Reroll => {
                    // CardReward.Reroll()
                    c.can_reroll = false;
                    c.rerolled = true;
                    c.cards.clear();
                    populate_card_reward(cx, who, c)?;
                    // The screen is rebuilt with freshly generated alternatives (no second reroll).
                    alts = card_reward_alternatives(cx, who, c)?;
                    end_selection = false;
                }
                CardRewardAlt::Custom { owner, completes_reward, ends_selection } => {
                    super::card_reward_alt_selected(cx, owner, c)?;
                    reward_complete = completes_reward;
                    end_selection = ends_selection;
                }
            }
        }
        if end_selection {
            break;
        }
    }
    Ok(reward_complete)
}

/// A random colorless/any card "choose one of three" style helper used by several models:
/// `CardFactory.CreateForReward` then a card-reward screen for exactly these cards.
pub fn offer_card_choice(cx: &mut Cx, who: PlayerId, options: CardCreationOptions, count: usize) -> R {
    offer_custom(cx, who, vec![Reward::cards(options, count)])
}

/// Upgrade status of reward cards is part of the card instance; this exposes the cards on offer.
pub fn reward_cards(r: &Reward) -> &[CardUid] {
    match r {
        Reward::Card(c) => &c.cards,
        _ => &[],
    }
}

/// `card::is_removable` re-export for reward filters.
pub fn removable(g: &Game, c: CardUid) -> bool {
    card::is_removable(g, c)
}

/// Draws from a fresh `Rng` handle (used by tests).
pub fn rng_snapshot(g: &Game, sel: RngSel) -> Rng {
    match sel {
        RngSel::Run(s) => g.rngs[s as usize].clone(),
        RngSel::Player(p, s) => g.player(p).rngs[s as usize].clone(),
        RngSel::Event => g.run().event.as_ref().expect("event").rng.clone(),
    }
}

/// With every potion slot full, lets the player discard one (the belt is usable on these
/// screens in the game). Returns whether a slot was freed.
pub fn make_room_for_potion(cx: &mut Cx, who: PlayerId) -> R<bool> {
    let slots: Vec<u8> = (0..cx.players[who.idx()].potions.len() as u8).filter(|i| cx.players[who.idx()].potions[*i as usize].is_some()).collect();
    if slots.is_empty() || !cx.players[who.idx()].can_remove_potions {
        return Ok(false);
    }
    let req = ChoiceRequest {
        player: who,
        kind: SelectKind::DiscardPotion,
        cards: Vec::new(),
        option_count: slots.len() as u16,
        min: 1,
        max: 1,
        can_skip: true,
        source: None,
        prompt: Prompt::None,
        pile: PileType::None,
        groups: Vec::new(),
        items: slots.iter().map(|i| ChoiceItem::Potion(cx.players[who.idx()].potions[*i as usize].as_ref().expect("potion").id)).collect(),
        page: None,
        board: None,
    };
    let Some(&pick) = cx.choose(req)?.first() else { return Ok(false) };
    potion::discard(cx, who, slots[pick as usize])?;
    Ok(true)
}
