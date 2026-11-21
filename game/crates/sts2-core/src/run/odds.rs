//! Port of `MegaCrit.Sts2.Core.Odds`: unknown-room odds, card rarity odds, potion reward odds.

use crate::dispatch as hook;
use crate::state::*;
use crate::types::*;

use super::types::*;

fn f(bits: u32) -> f32 {
    f32::from_bits(bits)
}

/// `AscensionHelper.GetValueIfAscension(Scarcity, a, b)` for floats.
fn scarcity(g: &Game, asc: f32, base: f32) -> f32 {
    if g.has_ascension(Ascension::Scarcity) {
        asc
    } else {
        base
    }
}

/// `UnknownMapPointOdds.ResetToBase()`
pub fn reset_unknown_odds(run: &mut Run) {
    for i in 0..4 {
        run.unknown_odds[i] = UNKNOWN_BASE_ODDS[i].to_bits();
    }
}

/// `UnknownMapPointOdds.Roll(blacklist, runState)`
pub fn roll_unknown_room_type(g: &mut Game, blacklist: &[RoomType]) -> RoomType {
    // `_nonEventOdds.Keys.Append(Event).Except(blacklist)`, then hooks; kept in ascending RoomType order for `Order().First()`.
    let mut types: Vec<RoomType> = UNKNOWN_ROOM_TYPES.iter().copied().chain([RoomType::Event]).filter(|t| !blacklist.contains(t)).collect();
    types = hook::modify_unknown_map_point_room_types(g, types);
    let mut room_type = if types.contains(&RoomType::Event) { RoomType::Event } else { *types.iter().min().expect("at least one room type") };
    let roll = g.rng(Stream::UnknownMapPoint).next_float(1.0);
    let mut acc = 0f32;
    let odds: [f32; 4] = std::array::from_fn(|i| f(g.run().unknown_odds[i]));
    for i in 0..4 {
        let rt = UNKNOWN_ROOM_TYPES[i];
        if types.contains(&rt) && !(odds[i] < 0.0) {
            acc += odds[i];
            if roll <= acc {
                room_type = rt;
                break;
            }
        }
    }
    for i in 0..4 {
        let rt = UNKNOWN_ROOM_TYPES[i];
        let base = UNKNOWN_BASE_ODDS[i];
        if room_type == rt {
            g.run_mut().unknown_odds[i] = base.to_bits();
        } else if types.contains(&rt) {
            let inc = hook::modify_odds_increase_for_unrolled_room_type(g, rt, base);
            let cur = f(g.run().unknown_odds[i]);
            g.run_mut().unknown_odds[i] = (cur + inc).to_bits();
        }
    }
    room_type
}

/// `CardRarityOdds.GetBaseOdds(type, rarity)`
fn base_odds(g: &Game, ty: CardRarityOddsType, rarity: CardRarity) -> f32 {
    match ty {
        CardRarityOddsType::EliteEncounter => match rarity {
            CardRarity::Common => scarcity(g, 0.549, 0.5),
            CardRarity::Uncommon => 0.4,
            _ => scarcity(g, 0.05, 0.1),
        },
        CardRarityOddsType::BossEncounter => match rarity {
            CardRarity::Rare => 1.0,
            _ => 0.0,
        },
        CardRarityOddsType::Shop => match rarity {
            CardRarity::Common => scarcity(g, 0.585, 0.54),
            CardRarity::Uncommon => 0.37,
            _ => scarcity(g, 0.045, 0.09),
        },
        CardRarityOddsType::RegularEncounter => match rarity {
            CardRarity::Common => scarcity(g, 0.615, 0.6),
            CardRarity::Uncommon => 0.37,
            _ => scarcity(g, 0.0149, 0.03),
        },
        CardRarityOddsType::Uniform => 0.33,
        CardRarityOddsType::None => panic!("type"),
    }
}

/// `CardRarityOdds.RollWithoutChangingFutureOdds(type, offset)`
fn roll_with_offset(g: &mut Game, p: PlayerId, ty: CardRarityOddsType, offset: f32) -> CardRarity {
    let num = g.player_rng(p, PStream::Rewards).next_float(1.0);
    let rare = base_odds(g, ty, CardRarity::Rare) + offset;
    if num < rare {
        return CardRarity::Rare;
    }
    if num < base_odds(g, ty, CardRarity::Uncommon) + rare {
        return CardRarity::Uncommon;
    }
    CardRarity::Common
}

/// `CardRarityOdds.RollWithoutChangingFutureOdds(type)`
pub fn roll_card_rarity_without_changing_future_odds(g: &mut Game, p: PlayerId, ty: CardRarityOddsType) -> CardRarity {
    let offset = f(g.player(p).card_rarity_offset);
    roll_with_offset(g, p, ty, offset)
}

/// `CardRarityOdds.Roll(type)`
pub fn roll_card_rarity(g: &mut Game, p: PlayerId, ty: CardRarityOddsType) -> CardRarity {
    let offset = if ty == CardRarityOddsType::BossEncounter { 0.0 } else { f(g.player(p).card_rarity_offset) };
    let rarity = roll_with_offset(g, p, ty, offset);
    if rarity == CardRarity::Rare {
        g.player_mut(p).card_rarity_offset = (-0.05f32).to_bits();
    } else {
        let growth = scarcity(g, 0.005, 0.01);
        let cur = f(g.player(p).card_rarity_offset);
        g.player_mut(p).card_rarity_offset = (cur + growth).min(0.4).to_bits();
    }
    rarity
}

/// `CardRarityOdds.RollWithBaseOdds(type)`
pub fn roll_card_rarity_with_base_odds(g: &mut Game, p: PlayerId, ty: CardRarityOddsType) -> CardRarity {
    let num = g.player_rng(p, PStream::Rewards).next_float(1.0);
    if num < base_odds(g, ty, CardRarity::Rare) {
        return CardRarity::Rare;
    }
    if num < base_odds(g, ty, CardRarity::Uncommon) {
        return CardRarity::Uncommon;
    }
    CardRarity::Common
}

/// `PotionRewardOdds.Roll(player, ascensionManager, roomType)`
pub fn roll_potion_reward(g: &mut Game, p: PlayerId, room_type: RoomType) -> bool {
    let current = f(g.player(p).potion_odds);
    let forced = hook::should_force_potion_reward(g, p, room_type);
    let bonus: f32 = if room_type != RoomType::Elite { 0.0 } else { 0.25 };
    let threshold = current + bonus * 0.5;
    let roll = g.player_rng(p, PStream::Rewards).next_float(1.0);
    if forced || roll < threshold {
        g.player_mut(p).potion_odds = (current - 0.1).to_bits();
        return true;
    }
    g.player_mut(p).potion_odds = (current + 0.1).to_bits();
    false
}
