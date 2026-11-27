//! Events: `EventModel`, `AncientEventModel`, `EventRoom`.
//!
//! An event's behaviour is ordinary code: it presents a page of options with
//! [`choose_option`] (the C# `SetEventState` + waiting for a click) and runs the chosen
//! handler, repeating until it finishes.

use crate::cmd::creature;
use crate::dispatch as hook;
use crate::dotnet::{Dec, Rng};
use crate::exec::{ChoiceItem, ChoiceRequest, Cx, OptionText, Prompt, SelectKind, VarValue, R};
use crate::gen::*;
use crate::registry::event_b;
use crate::state::*;
use crate::types::*;

use super::types::*;
use super::{event_seed, room_info_for};

/// One `EventOption`.
#[derive(Clone, Debug)]
pub struct EventOption {
    /// `TextKey`, e.g. `"WELLSPRING.pages.INITIAL.options.BOTTLE"`.
    pub key: String,
    /// `IsLocked` (constructed with a null `onChosen`).
    pub locked: bool,
    /// `Relic` shown on the option.
    pub relic: Option<RelicId>,
    /// Initial slot contents of a relic the event configured before offering it (`SetupForPlayer`).
    pub relic_state: Option<[i32; 6]>,
    /// Variables of this option's own title (`title.Add(..)` on the option's `LocString`). Display only.
    pub title_vars: Vec<(String, VarValue)>,
    /// Variables of this option's own description. Display only.
    pub description_vars: Vec<(String, VarValue)>,
}

impl EventOption {
    /// `new EventOption(this, handler, textKey)`
    pub fn new(key: impl Into<String>) -> EventOption {
        EventOption { key: key.into(), locked: false, relic: None, relic_state: None, title_vars: Vec::new(), description_vars: Vec::new() }
    }
    /// `new EventOption(this, null, textKey)`
    pub fn locked(key: impl Into<String>) -> EventOption {
        EventOption { key: key.into(), locked: true, relic: None, relic_state: None, title_vars: Vec::new(), description_vars: Vec::new() }
    }
    /// `RelicOption<T>(...)` / `.WithRelic<T>()`
    pub fn with_relic(mut self, r: RelicId) -> EventOption {
        self.relic = Some(r);
        self
    }
    /// The relic instance was set up before being offered: obtain it with these slot contents.
    pub fn with_relic_state(mut self, state: [i32; 6]) -> EventOption {
        self.relic_state = Some(state);
        self
    }
    /// `title.Add(key, value)` on this option's title: a number, plain text, or `@<table>:<key>`
    /// naming a localization entry. Display only.
    pub fn with_title_var(mut self, key: &str, value: impl Into<VarValue>) -> EventOption {
        self.title_vars.push((key.to_string(), value.into()));
        self
    }
    /// `description.Add(key, value)` on this option's description. Display only.
    pub fn with_description_var(mut self, key: &str, value: impl Into<VarValue>) -> EventOption {
        self.description_vars.push((key.to_string(), value.into()));
        self
    }
    /// The same variable in both the title and the description.
    pub fn with_var(self, key: &str, value: impl Into<VarValue>) -> EventOption {
        let value = value.into();
        self.with_title_var(key, value.clone()).with_description_var(key, value)
    }
    /// What the option's choice item carries for display.
    pub fn text(&self) -> OptionText {
        OptionText { title_vars: self.title_vars.clone(), description_vars: self.description_vars.clone(), relic_state: self.relic_state }
    }
}

/// `EventModel.Owner`: the player the event in progress belongs to.
pub fn owner(g: &Game) -> PlayerId {
    state(g).player
}

pub fn state(g: &Game) -> &EventState {
    g.run().event.as_ref().expect("no event in progress")
}
pub fn state_mut(g: &mut Game) -> &mut EventState {
    g.run_mut().event.as_mut().expect("no event in progress")
}

/// `DynamicVars[key].BaseValue` of the current event.
pub fn var(g: &Game, key: &str) -> Dec {
    state(g).vars.iter().find(|(k, _)| k == key).map(|(_, v)| *v).unwrap_or_else(|| panic!("event has no var {key:?}"))
}
/// `DynamicVars[key].IntValue`
pub fn var_int(g: &Game, key: &str) -> i32 {
    var(g, key).trunc_i32()
}
/// `DynamicVars[key].BaseValue = v` (also how `CanonicalVars` are declared, from `calculate_vars`).
pub fn set_var(g: &mut Game, key: &str, v: Dec) {
    let s = state_mut(g);
    match s.vars.iter_mut().find(|(k, _)| k == key) {
        Some(e) => e.1 = v,
        None => s.vars.push((key.to_string(), v)),
    }
}

/// `((StringVar)DynamicVars[key]).StringValue = v`: a text variable of the event's pages and options.
/// Display only. `v` is plain (English) text such as a model's `title()`, or `@<table>:<key>` naming
/// a localization entry (`@events:TRIAL.pages.NOBLE.description`, `@relics:BONE_TEA.description`).
pub fn set_str_var(g: &mut Game, key: &str, v: impl Into<String>) {
    let s = state_mut(g);
    let v = v.into();
    match s.str_vars.iter_mut().find(|(k, _)| k == key) {
        Some(e) => e.1 = v,
        None => s.str_vars.push((key.to_string(), v)),
    }
}
/// The current event's string var `key`, if set.
pub fn str_var<'a>(g: &'a Game, key: &str) -> Option<&'a str> {
    g.run.as_deref()?.event.as_ref()?.str_vars.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// `Rng` of the current event (`EventModel.Rng`): `event::with_rng(cx, |r| r.next_int_range(61, 100))`.
pub fn with_rng<T>(cx: &mut Cx, f: impl FnOnce(&mut Rng) -> T) -> T {
    super::with_rng(cx.g, RngSel::Event, |_, r| f(r))
}

/// `OptionKey(pageName, optionName)`: `"<EVENT>.pages.<PAGE>.options.<OPTION>"`.
pub fn option_key(id: EventId, page: &str, option: &str) -> String {
    format!("{}.pages.{}.options.{}", id.slug(), page, option)
}

/// `RelicOption<T>(pageName)`: an option that shows `relic`; its key is the relic's id entry.
pub fn relic_option(id: EventId, relic: RelicId, page: &str) -> EventOption {
    EventOption::new(option_key(id, page, relic.slug())).with_relic(relic)
}

/// An ancient's page of relic options (`AncientEventModel.RelicOption` handlers): the player picks
/// one, obtains its relic, and the event is `Done()`. Returns the relic that was chosen.
pub fn choose_ancient_relic(cx: &mut Cx, who: PlayerId, options: &[EventOption]) -> R<RelicId> {
    let id = state(cx.g).id;
    if options.is_empty() {
        // `SetInitialEventState`: no options means the ancient starts pre-finished.
        finish(cx, &format!("{}.pages.DONE.description", id.slug()))?;
        return Ok(RelicId::Circlet);
    }
    let pick = choose_option(cx, who, &format!("{}.pages.INITIAL.description", id.slug()), options)?;
    let relic = options[pick].relic.expect("ancient option without a relic");
    match options[pick].relic_state {
        Some(state) => crate::cmd::relic::obtain_with_state(cx, who, relic, state)?,
        None => crate::cmd::relic::obtain(cx, who, relic)?,
    };
    finish(cx, &format!("{}.pages.DONE.description", id.slug()))?;
    Ok(relic)
}

/// The room-entered hook and `AfterEventStarted` run once the first page exists, before the first click.
fn flush_enter_hooks(cx: &mut Cx) -> R {
    if state(cx.g).state_pending_enter {
        state_mut(cx.g).state_pending_enter = false;
        // `EventRoom.EnterInternal`: a combat-layout event builds its combat state right after `BeginEvent`.
        let id = state(cx.g).id;
        if let Some(e) = event_b(id).combat_layout_encounter() {
            let rolled = crate::combat::preroll_encounter_hp(cx.g, e);
            cx.run_mut().prerolled_monster_hp = rolled;
        }
        if !std::mem::replace(&mut cx.run_mut().event_room_entered, true) {
            let room = room_info_for(RoomType::Event);
            hook::after_room_entered(cx, &room)?;
        }
        let id = state(cx.g).id;
        event_b(id).after_event_started(cx)?;
        // `RunManager.EnterAct(0)`: `EnterMapCoord` has returned; `Hook.AfterActEntered` follows.
        super::flush_act_entered(cx)?;
    }
    Ok(())
}

/// `SetEventState(description, options)` and wait for the player: returns the chosen option's index.
pub fn choose_option(cx: &mut Cx, who: PlayerId, page_key: &str, options: &[EventOption]) -> R<usize> {
    flush_enter_hooks(cx)?;
    // A player who died during the event sees the game-over screen instead of another page.
    if cx.is_dead(who.creature()) {
        state_mut(cx.g).finished = true;
        return Err(crate::exec::Interrupt::Abort);
    }
    assert!(!options.is_empty(), "an event page needs at least one option");
    assert!(options.iter().any(|o| !o.locked), "event page {page_key} has only locked options");
    let req = ChoiceRequest {
        player: who,
        kind: SelectKind::Event,
        cards: Vec::new(),
        option_count: options.len() as u16,
        min: 1,
        max: 1,
        can_skip: false,
        source: None,
        prompt: Prompt::None,
        pile: PileType::None,
        groups: Vec::new(),
        items: options.iter().map(|o| ChoiceItem::EventOption { key: o.key.clone(), locked: o.locked, relic: o.relic, text: o.text() }).collect(),
        page: Some(page_key.to_string()),
        board: None,
    };
    let pick = cx.choose(req)?[0] as usize;
    assert!(!options[pick].locked, "locked event option chosen");
    Ok(pick)
}

/// `SetEventFinished(description)`: `IsFinished = true`, then `EnsureCleanup()` (`OnEventFinished`
/// runs once per event). The page key is kept as display state ([`closing_page`]): the finished
/// event stays in `Run::event`, with its vars, until the next room is entered.
pub fn finish(cx: &mut Cx, page_key: &str) -> R {
    flush_enter_hooks(cx)?;
    let s = state_mut(cx.g);
    let was_finished = std::mem::replace(&mut s.finished, true);
    s.closing_page = Some(page_key.to_string());
    if !was_finished {
        let id = state(cx.g).id;
        event_b(id).on_event_finished(cx)?;
    }
    Ok(())
}

/// The event that has just finished and the localization key of its closing description
/// (`SetEventFinished`), until the next room is entered. Display only.
pub fn closing_page(g: &Game) -> Option<(EventId, &str)> {
    let ev = g.run.as_deref()?.event.as_ref()?;
    if !ev.finished {
        return None;
    }
    Some((ev.id, ev.closing_page.as_deref()?))
}

/// `EnterCombatWithoutExitingEvent<T>(extraRewards, shouldResumeAfterCombat)`: the event's
/// function must return right after calling this; `resume` is called after the combat if requested.
pub fn enter_combat(cx: &mut Cx, encounter: EncounterId, extra_rewards: Vec<Reward>, should_resume: bool) -> R {
    enter_combat_with(cx, encounter, None, extra_rewards, should_resume)
}

/// [`enter_combat`] for an encounter the event configures first (`encounter.Setting = ..`):
/// `state` becomes the combat's `encounter_state`. After the combat, `resume` can read the
/// encounter's fields from `cx.run().last_encounter_state`.
pub fn enter_combat_with(cx: &mut Cx, encounter: EncounterId, encounter_state: Option<[i32; 4]>, extra_rewards: Vec<Reward>, should_resume: bool) -> R {
    cx.run_mut().pending_encounter_state = encounter_state;
    flush_enter_hooks(cx)?;
    let id = state(cx.g).id;
    let owner = owner(cx.g);
    cx.run_mut().after_combat = Some(AfterCombat::Event { event: id, owner, extra_rewards, resume: should_resume });
    {
        let idx = cx.act_index as usize;
        if let Some(e) = cx.run_mut().history.get_mut(idx).and_then(|l| l.last_mut()) {
            e.rooms.push(encounter.def().room);
        }
    }
    super::start_room_combat(cx, encounter)
}

/// `AncientEventModel.BeforeEventStarted`
fn ancient_before_event_started(cx: &mut Cx, who: PlayerId, id: EventId) -> R {
    if id == EventId::Neow {
        creature::set_current_hp_internal(cx.g, who.creature(), Dec::ZERO);
    }
    let c = cx.creature(who.creature());
    let mut amount = Dec::from_i32(c.max_hp - c.hp);
    if cx.has_ascension(Ascension::WearyTraveler) {
        amount = amount * crate::dec!(0.8);
    }
    creature::heal(cx, who.creature(), amount)
}

/// `EventRoom.EnterInternal` -> `EventModel.BeginEvent`, then the event runs to completion or to a combat.
pub fn visit(cx: &mut Cx, who: PlayerId, id: EventId) -> R {
    crate::coverage::hit(crate::coverage::Kind::Event, id as usize);
    let rng = Rng::new(event_seed(cx.g, who, id));
    cx.run_mut().event = Some(EventState { id, player: who, rng, vars: Vec::new(), str_vars: Vec::new(), state: [0; 8], cards: Vec::new(), finished: false, page: 0, closing_page: None, state_pending_enter: true });
    let b = event_b(id);
    if id.is_ancient() {
        ancient_before_event_started(cx, who, id)?;
    }
    b.before_event_started(cx)?;
    b.calculate_vars(cx)?;
    if cx.is_dead(who.creature()) {
        return finish(cx, "GENERIC.youAreDead.description");
    }
    if id.is_ancient() && !hook::should_allow_ancient(cx.g, id) {
        // No options are generated: the ancient is pre-finished.
        return finish(cx, "DONE");
    }
    b.run(cx)?;
    // An event that returned without presenting anything still fires its enter hooks.
    if cx.run().phase == Phase::Room && cx.run().event.is_some() {
        flush_enter_hooks(cx)?;
    }
    Ok(())
}

/// `EventModel.Resume(exitedRoom)` after an event combat.
pub fn resume(cx: &mut Cx, id: EventId) -> R {
    if cx.run().event.is_none() {
        return Ok(());
    }
    event_b(id).resume(cx)
}

/// `FakeMerchant.FoulPotionThrown(potion)`, called by the Foul Potion: forwarded to the event in progress.
pub fn foul_potion_thrown(cx: &mut Cx) -> R {
    let Some(id) = cx.run().event.as_ref().map(|e| e.id) else { return Ok(()) };
    event_b(id).foul_potion_thrown(cx)
}
