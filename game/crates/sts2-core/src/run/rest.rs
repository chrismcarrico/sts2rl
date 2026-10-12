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

/// `HealRestSiteOption.GetBaseHealAmount(creature)`
pub fn base_heal_amount(g: &Game) -> Dec {
    Dec::from_i32(g.creature(CreatureId::PLAYER).max_hp) * crate::dec!(0.3)
}

/// `HealRestSiteOption.GetHealAmount(player)`
pub fn heal_amount(g: &Game) -> Dec {
    hook::modify_rest_site_heal_amount(g, CreatureId::PLAYER, base_heal_amount(g))
}

/// `HealRestSiteOption.ExecuteRestSiteHeal(player, isMimicked)` (also `PlayerCmd.MimicRestSiteHeal`).
pub fn execute_rest_site_heal(cx: &mut Cx, is_mimicked: bool) -> R {
    let amount = heal_amount(cx.g);
    creature::heal(cx, CreatureId::PLAYER, amount)?;
    hook::after_rest_site_heal(cx, is_mimicked)?;
    let mut list = Vec::new();
    hook::modify_rest_site_heal_rewards(cx, &mut list, is_mimicked)?;
    rewards::offer_custom(cx, list)
}

/// `RestSiteOption.IsEnabled`
pub fn is_enabled(g: &Game, o: RestOption) -> bool {
    match o {
        RestOption::Smith { .. } => g.player.deck.iter().any(|c| g.card(*c).is_upgradable()),
        RestOption::Cook => g.player.deck.iter().filter(|c| card::is_removable(g, **c)).count() >= 2,
        _ => true,
    }
}

/// `RestSiteOption.OnSelect()`: returns false if the option was backed out of.
fn on_select(cx: &mut Cx, o: RestOption) -> R<bool> {
    match o {
        RestOption::Heal => {
            execute_rest_site_heal(cx, false)?;
            Ok(true)
        }
        RestOption::Smith { count } => {
            let prefs = card_select::Prefs::upgrade(count).cancelable().with_manual_confirmation();
            let sel = card_select::from_deck_for_upgrade(cx, prefs)?;
            if sel.is_empty() {
                return Ok(false);
            }
            for c in sel {
                card_cmd::upgrade(cx.g, c);
            }
            hook::after_rest_site_smith(cx)?;
            Ok(true)
        }
        RestOption::Lift | RestOption::Kindle => {
            // `Girya.TimesLifted++` / `PumpkinCandle.Rekindle()`: the owning relic acts.
            let id = if o == RestOption::Lift { RelicId::Girya } else { RelicId::PumpkinCandle };
            if let Some(r) = cx.get_relic(id) {
                relic_b(id).on_rest_site_option(cx, r, o)?;
            }
            Ok(true)
        }
        RestOption::Dig => {
            let relic = relic_bag::pull_next_relic_from_front(cx.g);
            relic_cmd::obtain(cx, relic)?;
            Ok(true)
        }
        RestOption::Cook => {
            let prefs = card_select::Prefs::remove(2).cancelable().with_manual_confirmation();
            let sel = card_select::from_deck_for_removal(cx, prefs, None)?;
            if sel.is_empty() {
                return Ok(false);
            }
            for c in sel {
                card_pile::remove_from_deck(cx, &[c])?;
            }
            creature::gain_max_hp(cx, CreatureId::PLAYER, Dec::from_i32(9))?;
            Ok(true)
        }
        RestOption::Clone => {
            let cards: Vec<CardUid> =
                cx.player.deck.iter().copied().filter(|c| cx.card(*c).enchant.as_ref().is_some_and(|e| e.id == EnchantmentId::Clone)).collect();
            for c in cards {
                let copy = super::clone_card(cx.g, c);
                card_pile::add_to(cx, copy, PileType::Deck)?;
            }
            Ok(true)
        }
        RestOption::Hatch => {
            relic_cmd::obtain(cx, RelicId::Byrdpip)?;
            Ok(true)
        }
    }
}

/// `RestSiteOption.Generate(player)`
pub fn generate_options(cx: &mut Cx) -> R<Vec<RestOption>> {
    let mut list = vec![RestOption::Heal, RestOption::Smith { count: 1 }];
    hook::modify_rest_site_options(cx, &mut list)?;
    Ok(list)
}

pub fn visit(cx: &mut Cx) -> R {
    // RestSiteSynchronizer.BeginRestSite happens before the room-entered hook.
    let mut options = generate_options(cx)?;
    let room = room_info_for(RoomType::RestSite);
    hook::after_room_entered(cx, &room)?;
    let mut chosen_any = false;
    loop {
        if options.is_empty() {
            break;
        }
        let selectable: Vec<usize> = (0..options.len()).filter(|i| is_enabled(cx.g, options[*i])).collect();
        if selectable.is_empty() {
            break;
        }
        let belt = crate::potion::usable_belt_potions(cx.g);
        let req = ChoiceRequest {
            kind: SelectKind::RestSite,
            cards: Vec::new(),
            option_count: (selectable.len() + belt.len()) as u16,
            min: 1,
            max: 1,
            // Leaving is possible once an option has been used.
            can_skip: chosen_any,
            source: None,
            prompt: Prompt::None,
            pile: PileType::None,
            groups: Vec::new(),
            items: selectable.iter().map(|i| ChoiceItem::RestOption(options[*i])).chain(belt.iter().map(|(_, id)| ChoiceItem::Potion(*id))).collect(),
            page: None,
        };
        let Some(&pick) = cx.choose(req)?.first() else { break };
        if pick as usize >= selectable.len() {
            // A belt potion (listed after the options as `ChoiceItem::Potion`): drink it.
            crate::potion::use_belt_potion(cx, belt[pick as usize - selectable.len()].0)?;
            if cx.lost {
                break;
            }
            continue;
        }
        let idx = selectable[pick as usize];
        if !on_select(cx, options[idx])? {
            continue;
        }
        chosen_any = true;
        if hook::should_disable_remaining_rest_site_options(cx.g) {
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
