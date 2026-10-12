# Notes: events-a

All 20 events are ported. Tests: `crates/sts2/tests/pkg_events_a.rs`. Review: `port/review/content-events.md`
(no finding in this package; its "Verdicts" section confirms every item the porter had marked as unsure).

## Helpers (`crates/sts2-content-events/src/helpers_events_a.rs`)

- `stable_shuffle_cards_event` / `upgrade_random_deck_cards`: `StableShuffle(Rng)` of deck cards with the
  event's Rng (`DoorsOfLightAndDark.Light`, `BattlewornDummy.Resume` setting 2).
- `zero_cost_not_x_filter`: `InfestedAutomaton.TouchCore`'s card filter, registered through
  `Registry::card_filter`; the index it gets is kept in a `OnceLock` (set once, in `register`).

## Dropped (presentation)

- `DollRoom`: `_ambienceHandle`, `BeforeEventStarted`, `OnEventFinished`, `StopAudio` (ambience audio only).
- `IsShared`: only changes the Rng seed slot in multiplayer.

## Decisions

- **Death inside an event.** `AbyssalBaths`, `ColossalFlower` and `DollRoom` deal damage and then call
  `SetEventState`. They return before the next page when the player is dead (`cx.is_dead(CreatureId::PLAYER)`);
  `event::choose_option` now makes the same check itself, so these guards are redundant. RNG draws that precede the
  page are still taken.
- **`DollRoom` doll options.** The C# builds them with the relic's title as text key, without setting
  `EventOption.Relic`. The port uses the key `DOLL_ROOM.pages.TAKE.options.TAKE` and attaches the relic with
  `.with_relic` so the choice is identifiable. Presentation only.
- **`BattlewornDummy`**: the encounter's `Setting` / `RanOutOfTime` are `encounter_state` slots 0 / 1 of
  `BattlewornDummyEventEncounter`, repeated here because content crates do not depend on each other.
- **`ColorfulPhilosophers`**: every character is unlocked in this port, so `IsAllowed` is always true and four pools
  are candidates.
- **`JungleMazeAdventure`**: `(decimal)Rng.NextFloat(-15f, 15f)` is `Dec::from_f32`; the gold vars are fractional and
  `gain_gold` truncates. The `_fx` `StableShuffle(Rng)` only orders VFX but draws from the event Rng, so a 3-element
  shuffle is kept.

## C# oddities kept

- **`LuminousChoir.IsAllowed`** reads `DynamicVars.Gold` of the *canonical* event, on which `CalculateVars` never ran:
  the threshold is the base 149 (`BASE_GOLD`), not the rolled price.
- `GraveOfTheForgotten.Confront` adds `Decay` *before* the selection.
- `ColossalFlower`: `Prize1..3` vars exist only for text; gold comes from `_prizeCosts[NumberOfDigs]`.
- `FieldOfManSizedHoles`: the `Gold` var (75) is declared and never used.
- `BrainLeech`: `CardChoiceCount` is declared and never used.
