# Core requests: tui

Update: requests 1-4 were fixed in the engine (Select indices range over `option_count`, locked
event options are listed, potion actions are legal on the map); the UI now relies on that.
Requests 5-9 are still open.

Engine gaps met while building `crates/sts2-tui`. None of them blocks the UI: each entry says
what the UI does today. Nothing outside `sts2-core/src/view.rs` (new, read-only) was changed.

## 1. `card-reward-alternatives-not-legal` — card rewards cannot be skipped or rerolled

`run/rewards.rs::select_card_reward` builds `items = cards + alternatives` (`CardRewardAlt::Skip`,
`Reroll`, relic-provided ones) and handles a pick `>= cards.len()` as an alternative, but
`Sim::compute_legal` counts options as `request.cards.len()` whenever `cards` is non-empty, and the
request has `can_skip: false`. So `Select { idx }` for an alternative is never legal: once a card
reward is opened the player must take a card (they can only avoid it by pressing Proceed on the
rewards screen without opening it). Observed in play, e.g. seed `TEST1` Ironclad, third decision.

Wanted: for `SelectKind::CardReward` the option count should be `items.len()` (or `option_count`,
which is already set to it).

UI today: the alternatives are listed after the cards, greyed out, and say "Not available."

## 2. `bundle-choice-option-count` — `ChooseABundle` offers one option per card, not per bundle

Same formula: `from_choose_a_bundle_screen` sets `cards` to the flattened bundles and
`option_count = bundles.len()`, so `legal_actions()` offers `Select` for every card index while the
caller indexes `bundles[pick]`. A pick `>= bundles.len()` is out of range for the caller. Found by
reading the code; no ported content raises this choice yet, so it was not observed in play.

Wanted: `option_count` when `groups` is non-empty.

UI today: one entry per bundle; any further `Select` the engine reports as legal shows up as a
plain `Select { idx: N }` button in an "other actions" row (the UI never hides a legal action).

## 3. `event-locked-options-dropped` — locked event options never reach the UI

`event::choose_option` filters locked options out of `ChoiceRequest.items`, so
`ChoiceItem::EventOption { locked }` is always `false` and a page's locked options (which the game
shows greyed out, with their own text) are invisible.

Wanted: all options in `items` with `locked` set, and only the unlocked ones selectable (e.g. a
`selectable: Vec<u16>` on the request, or `Select` indices that skip locked items).

UI today: renders `locked` items greyed if they ever appear, but assumes `items[i]` is `Select { idx: i }`.

## 4. `potions-outside-combat` — potions cannot be used or discarded outside combat

`potion::legal_potion_actions` is only reached from the combat branch of `compute_legal`, so on the
map and on every room screen there is no `UsePotion` (for `PotionUsage::AnyTime` potions) and no
`DiscardPotion`. Its own `usable` test already handles `!g.in_combat()`.

UI today: the potion inspector (`p`) is read-only outside combat.

## 5. `index-choices-carry-no-items` — `ChooseARelic` / `Options` requests have nothing to show

`card_select::choose_index` leaves `items` empty, so a UI can only print "Option 1..n". No ported
content calls it yet. Wanted: `ChoiceItem::Relic(..)` / `ChoiceItem::Text(..)` per option.

## 6. `multi-pick-cannot-be-undone` — a pick in a multi-card selection cannot be taken back

`Action::Select` only adds to `Pending.partial`; the game lets the player deselect before
confirming. UI today: picked cards are marked `[x]` and become inert.

## 7. `card-description-extra-args` — model-specific description variables

`CardModel.AddExtraArgsToDescription` overrides are not exposed (as of this branch only Mad
Science's rider flags need them), nor are the `LocString` variables some relics add at runtime
(`{StarterCard}`, `{AncientCard}`, `{Character}` ...). UI today: such placeholders print `?`.

## 8. `log-events-outlive-their-creatures` — `LogEvent` refers to creatures by id only

Events are drained after the step, when a monster that died (or the whole combat) may already be
disposed; the log then cannot name the creature. `MonsterMove { move_idx }` likewise needs the
live monster to find its move graph. Wanted: `MonsterId` (and the move's state id) in the events.
There are also no events for orbs (channel/evoke), cards created or exhausted by effects, or
max-HP changes. UI today: resolves names at drain time and prints `?` when the creature is gone.

## 9. Small conveniences (not blocking)

- `Sim::legal_actions(&mut self)`: rendering wants `&Sim`; the UI caches the list after each step.
- No run statistics (elites/bosses slain, gold gained, damage dealt) for the game-over screen.
- The room an Unknown map point turned out to be is only in `run.history`; the map keeps showing `?`.
- `rest::RestOption::Cook`'s numbers (2 cards, 9 Max HP), Kindle's 5 charges and Lift's
  `3 - TimesLifted` are literals inside `rest::on_select`; the UI repeats them for the option text.
- Ancients have no `pages.INITIAL.description` entry in the localization tables (the game shows
  dialogue from `ancients.json`), so the page key in `ChoiceRequest.page` resolves to nothing.
