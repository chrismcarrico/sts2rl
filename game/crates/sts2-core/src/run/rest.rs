//! Rest site: `RestSiteOption` and its subclasses, `RestSiteSynchronizer`.

use serde::{Deserialize, Serialize};

use crate::card;
use crate::cmd::{card as card_cmd, card_pile, card_select, creature, relic as relic_cmd};
use crate::dispatch as hook;
use crate::dotnet::Dec;
use crate::exec::{ChoiceItem, ChoiceRequest, Cx, Prompt, SelectKind, R};
use crate::gen::*;
use crate::registry::relic_b;
use crate::state::*;
use crate::types::*;

use super::relic_bag;
use super::rewards;
use super::room_info_for;

/// `RestSiteOption` subclasses (by `OptionId`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum RestOption {
    Heal,
    /// `SmithRestSiteOption` with its `SmithCount`.
    Smith { count: i32 },
    Lift,
    Dig,
    Cook,
    Kindle,
    Clone,
    Hatch,
}

/// `CookRestSiteOption._cardsToRemove`
pub const COOK_CARDS_TO_REMOVE: i32 = 2;
/// `CookRestSiteOption._maxHpGain`
pub const COOK_MAX_HP_GAIN: i32 = 9;
/// `KindleRestSiteOption.Description`'s `RekindleAmount` (`PumpkinCandle.kindleAmount`).
pub const KINDLE_AMOUNT: i32 = 5;
/// `LiftRestSiteOption.Description`: `3 - relic.TimesLifted` (`Girya.maxLifts`).
pub const MAX_LIFTS: i32 = 3;

/// The numbers a rest-site option's description shows (`RestSiteOption.Description`'s
/// `description.Add(name, value)`), by variable name. Display only.
pub fn option_text_vars(g: &Game, who: PlayerId, o: RestOption) -> Vec<(&'static str, i32)> {
    match o {
        RestOption::Heal => vec![("Heal", heal_amount(g, who).trunc_i32())],
        RestOption::Smith { count } => vec![("Count", count)],
        RestOption::Lift => {
            // `Girya.TimesLifted` is what the relic's counter displays.
            let lifted = g.get_relic_of(who, RelicId::Girya).and_then(|r| relic_b(RelicId::Girya).display_amount(g, r)).unwrap_or(0);
            vec![("LiftsLeft", MAX_LIFTS - lifted)]
        }
        RestOption::Cook => vec![("Cards", COOK_CARDS_TO_REMOVE), ("MaxHp", COOK_MAX_HP_GAIN)],
        RestOption::Kindle => vec![("RekindleAmount", KINDLE_AMOUNT)],
        RestOption::Dig | RestOption::Clone | RestOption::Hatch => Vec::new(),
    }
}

/// `HealRestSiteOption.GetBaseHealAmount(creature)`
pub fn base_heal_amount(g: &Game, who: PlayerId) -> Dec {
    Dec::from_i32(g.creature(who.creature()).max_hp) * crate::dec!(0.3)
}

/// `HealRestSiteOption.GetHealAmount(player)`
pub fn heal_amount(g: &Game, who: PlayerId) -> Dec {
    hook::modify_rest_site_heal_amount(g, who.creature(), base_heal_amount(g, who))
}

/// `HealRestSiteOption.ExecuteRestSiteHeal(player, isMimicked)` (also `PlayerCmd.MimicRestSiteHeal`).
pub fn execute_rest_site_heal(cx: &mut Cx, who: PlayerId, is_mimicked: bool) -> R {
    let amount = heal_amount(cx.g, who);
    creature::heal(cx, who.creature(), amount)?;
    hook::after_rest_site_heal(cx, who, is_mimicked)?;
    let mut list = Vec::new();
    hook::modify_rest_site_heal_rewards(cx, who, &mut list, is_mimicked)?;
    rewards::offer_custom(cx, who, list)
}

/// `RestSiteOption.IsEnabled`
pub fn is_enabled(g: &Game, who: PlayerId, o: RestOption) -> bool {
    match o {
        RestOption::Smith { .. } => g.players[who.idx()].deck.iter().any(|c| g.card(*c).is_upgradable()),
        RestOption::Cook => g.players[who.idx()].deck.iter().filter(|c| card::is_removable(g, **c)).count() >= COOK_CARDS_TO_REMOVE as usize,
        _ => true,
    }
}

/// `RestSiteOption.OnSelect()`: returns false if the option was backed out of.
fn on_select(cx: &mut Cx, who: PlayerId, o: RestOption) -> R<bool> {
    match o {
        RestOption::Heal => {
            execute_rest_site_heal(cx, who, false)?;
            Ok(true)
        }
        RestOption::Smith { count } => {
            let prefs = card_select::Prefs::upgrade(count).cancelable().with_manual_confirmation();
            let sel = card_select::from_deck_for_upgrade(cx, who, prefs)?;
            if sel.is_empty() {
                return Ok(false);
            }
            for c in sel {
                card_cmd::upgrade(cx.g, c);
            }
            hook::after_rest_site_smith(cx, who)?;
            Ok(true)
        }
        RestOption::Lift | RestOption::Kindle => {
            // `Girya.TimesLifted++` / `PumpkinCandle.Rekindle()`: the owning relic acts.
            let id = if o == RestOption::Lift { RelicId::Girya } else { RelicId::PumpkinCandle };
            if let Some(r) = cx.get_relic_of(who, id) {
                relic_b(id).on_rest_site_option(cx, r, o)?;
            }
            Ok(true)
        }
        RestOption::Dig => {
            let relic = relic_bag::pull_next_relic_from_front(cx.g, who);
            relic_cmd::obtain(cx, who, relic)?;
            Ok(true)
        }
        RestOption::Cook => {
            let prefs = card_select::Prefs::remove(COOK_CARDS_TO_REMOVE).cancelable().with_manual_confirmation();
            let sel = card_select::from_deck_for_removal(cx, who, prefs, None)?;
            if sel.is_empty() {
                return Ok(false);
            }
            for c in sel {
                card_pile::remove_from_deck(cx, &[c])?;
            }
            creature::gain_max_hp(cx, who.creature(), Dec::from_i32(COOK_MAX_HP_GAIN))?;
            Ok(true)
        }
        RestOption::Clone => {
            let cards: Vec<CardUid> =
                cx.players[who.idx()].deck.iter().copied().filter(|c| cx.card(*c).enchant.as_ref().is_some_and(|e| e.id == EnchantmentId::Clone)).collect();
            for c in cards {
                let copy = super::clone_card(cx.g, c);
                card_pile::add_to(cx, copy, PileType::Deck)?;
            }
            Ok(true)
        }
        RestOption::Hatch => {
            relic_cmd::obtain(cx, who, RelicId::Byrdpip)?;
            Ok(true)
        }
    }
}

/// `RestSiteOption.Generate(player)`
pub fn generate_options(cx: &mut Cx, who: PlayerId) -> R<Vec<RestOption>> {
    let mut list = vec![RestOption::Heal, RestOption::Smith { count: 1 }];
    hook::modify_rest_site_options(cx, who, &mut list)?;
    Ok(list)
}

/// `RestSiteRoom.EnterInternal`: every player's options (`RestSiteSynchronizer.BeginRestSite`,
/// before the room-entered hook), the hook, then each player picks.
// MP-APPROX: the players pick one after another in slot order (the original lets them pick at the
// same time).
pub fn visit(cx: &mut Cx) -> R {
    let mut all = Vec::new();
    for who in cx.player_ids() {
        all.push(if cx.is_alive(who.creature()) { generate_options(cx, who)? } else { Vec::new() });
    }
    let room = room_info_for(RoomType::RestSite);
    hook::after_room_entered(cx, &room)?;
    // MP-APPROX: a player who died outside combat does not rest (as for shops).
    for (k, options) in all.into_iter().enumerate() {
        if cx.lost {
            break;
        }
        let who = PlayerId(k as u8);
        if cx.is_alive(who.creature()) {
            rest_for(cx, who, options)?;
        }
    }
    Ok(())
}

/// One player's turn at the rest site.
fn rest_for(cx: &mut Cx, who: PlayerId, mut options: Vec<RestOption>) -> R {
    let mut chosen_any = false;
    loop {
        if options.is_empty() {
            break;
        }
        let selectable: Vec<usize> = (0..options.len()).filter(|i| is_enabled(cx.g, who, options[*i])).collect();
        if selectable.is_empty() {
            break;
        }
        let req = ChoiceRequest {
            player: who,
            kind: SelectKind::RestSite,
            cards: Vec::new(),
            option_count: selectable.len() as u16,
            min: 1,
            max: 1,
            // Leaving is possible once an option has been used.
            can_skip: chosen_any,
            source: None,
            prompt: Prompt::None,
            pile: PileType::None,
            groups: Vec::new(),
            items: selectable.iter().map(|i| ChoiceItem::RestOption(options[*i])).collect(),
            page: None,
            board: None,
        };
        let Some(&pick) = cx.choose(req)?.first() else { break };
        let idx = selectable[pick as usize];
        if !on_select(cx, who, options[idx])? {
            continue;
        }
        chosen_any = true;
        if hook::should_disable_remaining_rest_site_options(cx.g, who) {
            options.clear();
        } else {
            options.remove(idx);
        }
        if cx.lost {
            break;
        }
    }
    Ok(())
}
