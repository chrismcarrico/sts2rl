# Notes: events-ancient (ancients)

Covers the seven ancients `Darv`, `Nonupeipe`, `Orobas`, `Pael`, `Tanx`, `Tezcatara`, `Vakuu` (`Neow` was the worked
example); the other events of the package are in `port/notes/events-bespoke.md`. All are ported. Tests:
`crates/sts2/tests/pkg_events_ancient.rs`. Review: `port/review/content-events.md` (no finding; its "Verdicts" section
confirms every item the porter had marked as unsure).

## How the ancients are written

Each `run` is the C# `GenerateInitialOptions` followed by `event::choose_ancient_relic` (every option uses the
default `RelicOption` handler: obtain the relic, `Done()`). Draws on the event's Rng (`event::with_rng`) are made in
the C# order, at option-generation time. Relics the C# configures before offering them (`DustyTome`, `SeaGlass`,
`TouchOfOrobas`) are offered with `.with_relic_state(..)`, using the layouts in `sts2_core::shared::relics`.

Helpers (`crates/sts2-content-events/src/helpers_events_ancient.rs`): `relic_options`, `count_enchantable`.

## Deliberate simplifications

- `Vakuu.CalculateVars`: `Visits` is `AncientStats[Id].GetVisitsAs(character) + 1` from the progress save. There is no
  progress save, so the var is always 1. It is only read by text.
- `Darv`: `!owner.RunState.Modifiers.Any(m => m.ClearsPlayerDeck)` is always true (a run has no modifiers).
- `Orobas`: `run::unlocked_characters()` assumes every character is unlocked.
- `Orobas` / `ArchaicTooth.SetupForPlayer`: the C# also creates the transformed card at option-generation time to
  fill the relic's description fields. That orphan card is never added to a pile and draws no RNG; the port does not
  create it. Only card-uid numbering could differ.
- `ReplaceNullOptions` (`EventModel`) is not modelled by the framework; no ancient here can produce a null option.

## C# oddities kept

- `Orobas`: when neither Touch of Orobas nor Archaic Tooth can be set up the third option is the locked
  `OPTION_POOL_3_LOCKED`; `NextItem` still draws on the one-element list.
- `Pael`: `list.AddRange(list)` doubles the second pool before Growth is added.
- `Tezcatara`: the Nutritious Soup condition is "a card with the Strike tag and Basic rarity", not "a starter Strike
  of this character".
