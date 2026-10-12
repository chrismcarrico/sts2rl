# Core requests: events-a

All requests are closed: `run::has_event_pet` + `RelicDef::adds_pet` (`ByrdonisNest`), `relic_bag::has_available_relics`
(`LuminousChoir`), `CardCmd::transform_to_random` (`AromaOfChaos`), and `event::choose_option` aborts by itself when the
player died during the event.

## Open (convenience)

- `CardPileCmd::stable_shuffle_cards` only takes a run `Stream`; `StableShuffle(Rng)` with the **event's** Rng
  (`DoorsOfLightAndDark`, `BattlewornDummy`) is `helpers_events_a::stable_shuffle_cards_event` (same comparator, then
  `event::with_rng(cx, |r| r.shuffle(list))`).
