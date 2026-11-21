//! Treasure room: `TreasureRoom`, `TreasureRoomRelicSynchronizer`, `OneOffSynchronizer.DoTreasureRoomRewards`.

use crate::cmd::{player as player_cmd, relic as relic_cmd};
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{ChoiceItem, ChoiceRequest, Cx, Prompt, SelectKind, R};
use crate::gen::*;
use crate::state::*;
use crate::types::*;

use super::relic_bag::{self, Bag};
use super::rewards;
use super::types::*;
use super::{room_info_for, with_rng};

/// `TreasureRoom.EnterInternal`: the room-entered hook, the relics on offer
/// (`TreasureRoomRelicSynchronizer.BeginRelicPicking`), then each player opens the chest.
// MP-APPROX: one relic per player, rolled in slot order, each player taking or leaving their own
// (the synchronizer that lets players claim relics is not preserved).
pub fn visit(cx: &mut Cx) -> R {
    let room = room_info_for(RoomType::Treasure);
    hook::after_room_entered(cx, &room)?;
    let mut relics = Vec::new();
    for who in cx.player_ids() {
        let mut relic: Option<RelicId> = None;
        if cx.is_alive(who.creature()) && hook::should_generate_treasure(cx.g, who) {
            let rarity = with_rng(cx.g, RngSel::Run(Stream::TreasureRoomRelics), |_, r| relic_bag::roll_relic_rarity(r));
            relic = Some(relic_bag::pull_from_front(cx.g, Bag::Shared, rarity, &|_, _| true).unwrap_or(RelicId::Circlet));
        }
        relics.push(relic);
    }
    // MP-APPROX: a player who died outside combat does not open the chest (as for shops).
    for (k, relic) in relics.into_iter().enumerate() {
        let who = PlayerId(k as u8);
        if cx.is_alive(who.creature()) {
            open_chest(cx, who, &room, relic)?;
        }
    }
    Ok(())
}

/// `OneOffSynchronizer.DoTreasureRoomRewards` and the relic pick, for one player.
fn open_chest(cx: &mut Cx, who: PlayerId, room: &crate::hooks::RoomInfo, relic: Option<RelicId>) -> R {
    // Opening the chest: DoTreasureRoomRewards
    if hook::should_generate_treasure(cx.g, who) {
        let mut gold = cx.player_rng(who, PStream::Rewards).next_int_range(42, 53) as f64;
        if cx.has_ascension(Ascension::Poverty) {
            gold *= 0.75;
        }
        player_cmd::gain_gold(cx, who, Dec::from_i32(gold as i32))?;
        crate::run::treasure_extra_gold(cx)?;
    }
    // TreasureRoom.DoExtraRewardsIfNeeded: `NTreasureRoom.OpenChest` awaits it before the relic
    // collection is shown, so hook-added rewards are offered ahead of the relic pick.
    let generated = rewards::generate(cx, who, Vec::new(), Some(room))?;
    if !generated.is_empty() {
        rewards::offer_already_generated(cx, who, generated)?;
    }
    if let Some(r) = relic {
        let req = ChoiceRequest {
            player: who,
            kind: SelectKind::Treasure,
            cards: Vec::new(),
            option_count: 1,
            min: 1,
            max: 1,
            can_skip: true,
            source: None,
            prompt: Prompt::None,
            pile: PileType::None,
            groups: Vec::new(),
            items: vec![ChoiceItem::Relic(r)],
            page: None,
            board: None,
        };
        if !cx.choose(req)?.is_empty() {
            relic_cmd::obtain(cx, who, r)?;
        }
    }
    Ok(())
}
