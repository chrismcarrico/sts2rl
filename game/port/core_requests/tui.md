# Core requests: tui

Engine gaps met while building `crates/sts2-tui`. None of them blocks the UI: each open entry says
what the UI does today.

## Closed

Everything here is display data: it does not change what the game does or which random numbers it
draws. Tests are in `crates/sts2/tests/tui_support.rs`; the UI side is tested in
`crates/sts2-tui/tests/headless.rs`.

First round: card-reward alternatives and bundles are selectable (`option_count`), locked event
options are listed, potions are usable on the map and on room screens
(`SelectKind::is_room_screen`), `Action::Deselect` takes back a pick, `ChoiceItem::Cell { x, y }`,
`EventState::str_vars` + `event::set_str_var` / `str_var` (set in 27 events),
`LogEvent::CreatureAdded { monster }`, `LogEvent::OrbChanneled` / `OrbEvoked`, `view::card_text_vars` /
`relic_text_vars` / `power_text_vars`, `view::visited_room_type`, `view::run_summary`.

Second round (`SAVE_VERSION` is 3):

- **Per-option event text vars.** `EventOption::with_title_var` / `with_description_var` / `with_var`
  (a number, plain text, or `@<table>:<key>`); `ChoiceItem::EventOption { text: OptionText, .. }` carries
  `title_vars`, `description_vars` and `relic_state` (the slots of a relic the event configured before
  offering it). Set in The Future of Potions (`Rarity` of the title, `Potion` / `Rarity` / `Type` of the
  description) and The Doll Room (`RelicName`). The other C# options built from their own `LocString`s
  need nothing: Ranwid's use event-level `StringVar`s (already set), Neow's modifier options belong to
  custom modifiers (out of scope), The Architect's dialogue buttons are read from `ancients.json` by the UI.
- **`card_select::choose_index_of(cx, kind, items, ..)` / `choose_relic(cx, relics, ..)`** fill
  `ChoiceRequest::items`; `choose_index` is the item-less form. No content calls them yet.
- **Crystal Sphere board.** `ChoiceRequest::board: Option<Box<Board>>` (`width`, `height`, row-major
  `cells: Vec<BoardCell>` = `Hidden` / `Empty` / `Item(BoardItem)`, `divinations_left`, `tool`); the
  page is the plain key `CRYSTAL_SPHERE.minigame`.
- **Log.** `LogEvent::MonsterMove { creature, move_idx, monster, move_id }` names the monster and the
  move's state id (`"STUNNED"` for a stun). `LogEvent::MaxHpChanged { target, delta }` from
  `CreatureCmd::set_max_hp`. Cards created or exhausted by effects needed no new event: they are the
  existing `LogEvent::CardMoved` with `from: PileType::None` / `to: PileType::Exhaust` (emitted at the one
  choke point in `cmd/card_pile.rs`), which the UI now prints.
- **`RelicBehavior::text_vars(g, Option<&RelicInst>)`** and **`CardBehavior::text_vars(g, card)`**,
  implemented in the classes' own files: Sea Glass, Dusty Tome, Touch of Orobas, Pael's Tooth, Pael's
  Claw, Pael's Growth, Royal Stamp, Archaic Tooth, Wongo's Mystery Ticket (`RemainingCombats`), Bone Tea
  and Ember Tea (`Combats`), Winged Boots (`Rooms`), Mad Science. `view::relic_text_vars`,
  `relic_inst_text_vars`, `offered_relic_text_vars(g, id, state)` and `card_text_vars` call them; `view.rs`
  no longer knows any slot layout. `TextVar::Int` is new.
- **Closing event page.** `event::finish(page)` keeps the key in `EventState::closing_page`; the finished
  event stays in `Run::event` (with its vars) until the next room is entered, and
  `event::closing_page(g)` returns `(EventId, key)`. No decision point is added.
- **Rest site numbers.** `rest::COOK_CARDS_TO_REMOVE`, `COOK_MAX_HP_GAIN`, `KINDLE_AMOUNT`, `MAX_LIFTS`
  and `rest::option_text_vars(g, option)` (`Heal`, `Count`, `LiftsLeft`, `Cards`, `MaxHp`, `RekindleAmount`).
- **`Sim::list_legal_actions(&self) -> Vec<Action>`** for callers that only hold `&Sim`.
  `legal_actions(&mut self)` keeps its signature and its lazy cache: computing eagerly after each step
  would break callers (tests) that edit `sim.g` between a step and the next `legal_actions()`.
- **`Sim::debug_add_gold(n)` / `Sim::debug_give_potion(id)`** work while a choice is pending: the edit is
  recorded with the answers (`BeltAction::Debug(DebugEdit)`) and re-applied at the same point on every
  replay, so it neither gets lost nor changes what happened before it. (This added one match arm inside
  `Cx::choose`.)

## Open

### 1. Run statistics

There are no run totals (gold gained, damage dealt, cards played). `view::run_summary` derives floors,
bosses and elites slain from `run.history`; a fight the run ended in does not count.

### 2. Archaic Tooth's cards are derived, not stored

The C# saves `StarterCard` / `AncientCard` on the relic. `ArchaicTooth::text_vars` derives them instead
(on offer: the deck's transcendence starter card; held: the ancient card in the deck), so no relic slot
is written. Consequences: an upgraded starter card is named without its `+`, and once the ancient card
has left the deck the description falls back to its generic wording. Storing the two card ids in the
relic's slots at pickup would fix both, at the price of changing a saved value.

### 3. Requests are not rebuilt after a `debug_*` edit or a belt potion

A screen that was built before the edit keeps its request: an event option that was locked for lack of
gold stays locked until the page is asked again (shop affordability is the one thing refreshed). Editing
`sim.g` directly while a choice is pending is still lost on the next replay; use the `debug_*` entry points.

### 4. Small things (UI works around them)

- Sea Glass's title depends on its character (`SEA_GLASS.<CHARACTER>.title`); the UI shows "Sea Glass".
- Mad Science's `CardType` description argument is not part of `text_vars`; the UI takes it from the
  card's type.
- Ancients have no page text in the tables; the UI shows the epithet and the first-visit dialogue from
  `ancients.json` (`<ANCIENT>.talk.<CHARACTER>.0-<n>`), and nothing as their closing page. Visit counts
  (a profile) do not exist, so it is always the first-visit dialogue.
- The Trial shows its case pages under the inner keys; the UI wraps them in `TRIAL.trialFormat` when the
  `TrialStory` string var names the page. The entry page says "Entrant -1" on a run that entered the
  event through `debug_enter_event` (not checked on a normally reached Trial).
- `LogEvent::MaxHpChanged` is also emitted for monsters whose max HP is set after they spawn; the UI
  prints it for the player only.
