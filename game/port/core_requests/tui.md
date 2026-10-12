# Core requests: tui

Engine gaps met while building `crates/sts2-tui`. None of them blocks the UI: each entry says what
the UI does today.

## Closed

Fixed in the engine since the first version, and used by the UI now: card-reward alternatives and
bundles are selectable (`option_count`), locked event options are listed, potions are usable on the
map and on room screens (`SelectKind::is_room_screen`), `Action::Deselect` takes back a pick.

Done as part of the TUI work (small, additive, tested in `crates/sts2/tests/tui_support.rs`):

- `ChoiceItem::Cell { x, y }` for the Crystal Sphere's fogged cells (was `Text("CELL x,y")`).
- `EventState::str_vars` + `event::set_str_var` / `str_var`: the events' `StringVar`s (titles,
  `@<table>:<key>` references to localization entries). Set in 27 events. `SAVE_VERSION` is 2.
- `LogEvent::CreatureAdded { monster }`, `LogEvent::OrbChanneled`, `LogEvent::OrbEvoked` (display only).
- `view.rs`: `card_text_vars` / `relic_text_vars` / `power_text_vars` (Mad Science's riders, relic
  and power `StringVar`s), `visited_room_type`, `run_summary`.

## Open

### 1. `event-option-text-vars` — per-option text variables

`THE_FUTURE_OF_POTIONS.pages.INITIAL.options.POTION` is offered up to three times on one page, each
with its own `{Potion}`, `{Rarity}` (potion rarity in the title, card rarity in the description) and
`{Type}`; the rolled card type is a local of the event's `run`. Event string vars are per event, so
these print `?`. Wanted: text vars on `EventOption` / `ChoiceItem::EventOption`.
(The Doll Room's `{RelicName}` is the same shape, but the UI takes it from the option's relic.)

### 2. `index-choices-carry-no-items` — `choose_index` requests have nothing to show

`card_select::choose_index` (`ChooseARelic`, plain `Options`) leaves `items` empty. No content calls
it today (the only `Options` choice is the Crystal Sphere, which fills `items` itself), so this was
not observed. UI today: such a choice is titled after its `source` model and lists `Option 1..n`.
Wanted: `ChoiceItem::Relic(..)` / `ChoiceItem::Text(..)` per option when someone starts using it.

### 3. `crystal-sphere-board-in-page-key` — the board is packed into `ChoiceRequest.page`

`CRYSTAL_SPHERE.minigame|<divinations>|<BIG or SMALL>|<rows>`; the UI parses it
(`text::sphere_of`). It works, but a structured field would be sturdier. Items that are only partly
uncovered show their symbol on the cells already cleared, as the page string reports them.

### 4. `log-monster-move-needs-live-monster`

`LogEvent::MonsterMove { move_idx }` needs the live monster to find its move graph
(`monster::graph_of(g, creature)`). The UI names the monster from its cache but prints "<monster>
acts" when the creature is gone by the time the log is drained. Wanted: the move's state id (or the
`MonsterId`) in the event. Still no events for cards created or exhausted by effects, or max-HP changes.

### 5. `relic-text-vars-in-content` — Archaic Tooth

`ArchaicTooth`'s `StarterCard` / `AncientCard` come from `TRANSCENDENCE_UPGRADES`, which lives in
the relics content crate; `view::relic_text_vars` cannot reach it, so the description keeps its
generic wording ("a starter card into an ancient version"). The other per-instance relic values
are read from `RelicInst::state` slots whose layout `view.rs` repeats from the content files
(Sea Glass, Dusty Tome, Touch of Orobas, Pael's Tooth; Mad Science's `state[0..2]`): a
`RelicBehavior::text_vars` hook would remove that duplication.
Relic counters that the game also writes into the description (`WongosMysteryTicket.RemainingCombats`
and similar) show their canonical value; the live number is in the relic's counter.

### 6. Small things (not blocking)

- `Sim::legal_actions(&mut self)`: rendering wants `&Sim`; the UI caches the list after each step.
- No run statistics (gold gained, damage dealt); `view::run_summary` derives bosses and elites
  slain from `run.history` (a fight the run ended in does not count).
- `rest::RestOption::Cook`'s numbers (2 cards, 9 Max HP), Kindle's 5 charges and Lift's
  `3 - TimesLifted` are literals inside `rest::on_select`; the UI repeats them for the option text.
- Ancients have no page text in the tables; the UI shows the epithet and the first-visit dialogue
  from `ancients.json` (`<ANCIENT>.talk.<CHARACTER>.0-<n>`). The Architect's `…dialogue.<n>` option
  keys are mapped onto those lines the same way. Visit counts (a profile) do not exist, so it is
  always the first-visit dialogue.
- The Trial shows its case pages under the inner keys; the UI wraps them in `TRIAL.trialFormat`
  when the `TrialStory` string var names the page. The entry page says "Entrant -1" on a run that
  entered the event through `debug_enter_event` (not checked on a normally reached Trial).
- `event::finish(page)` drops the final page text, so an event's closing description is never shown.
- Mutating `sim.g` directly while a choice is pending is lost on the next replay (the snapshot in
  `Pending::base` wins) and does not invalidate the cached legal actions; tools that want to hand
  out potions or gold mid-screen need a `debug_*` entry point like `debug_set_player_hp`.
