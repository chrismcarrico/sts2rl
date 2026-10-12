# Core requests: events-bespoke (`TheArchitect`, `TinkerTime`, `Trial`, `EndlessConveyor`, `FakeMerchant`, `CrystalSphere`)

Nothing is blocked. Closed: `EventBehavior::foul_potion_thrown` + `event::foul_potion_thrown` (the Foul Potion reaches
`FakeMerchant` through the belt, which is usable while a screen is open), `run::abandon` (`Trial.DoubleDown`),
`ChoiceItem::Cell` (the Crystal Sphere grid).

## Open (nothing depends on them)

- **`event-flush-enter-hooks`**: `run::event::flush_enter_hooks` is private and only `choose_option` / `finish` /
  `enter_combat*` call it. `FakeMerchant`, whose first screen is a `cx.choose` with `SelectKind::Shop` rather than an
  `EventOption` page, carries its own copy (`fake_merchant::flush_enter_hooks`).
- **`event-string-vars`**: `EventState::vars` holds `Dec` only. `EndlessConveyor`'s `CurrentDishTitle` /
  `LastDishTitle`, `CrystalSphere`'s `CurseTitle` and `Trial`'s `TrialStory` / `TrialResult` are `StringVar`s that only
  feed page text; they are not stored.
