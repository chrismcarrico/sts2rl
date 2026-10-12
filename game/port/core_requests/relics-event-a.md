# Core requests: relics-event-a

Nothing is blocked. Closed: `PotionCmd::try_to_procure_at` (`AlchemicalCoffer`), `RelicCmd::obtain_with_state` /
`EventOption::with_relic_state` + `shared::relics::dusty_tome` (`DustyTome`), `map::golden_path` + `run::generate_map`
(`GoldenCompass`), `shop::purchase_everything` (`LordsParasol`), the card-reward REROLL alternative disappearing after
one use, merchant `UpdateEntries` writing the hook's replacement back, `is_allowed_at_neow` delegating to `is_allowed`,
card rewards reacting to relics obtained while on offer. `ArchaicTooth.TranscendenceUpgrades` is
`shared::relics::TRANSCENDENCE_UPGRADES`; `CardCmd.TransformTo<T>` is `CardCmd::transform_to`.

## Open (conventions the engine could own; no gameplay effect)

- `MapPoint::quests` is a `Vec<CardId>`; `FurCoat` marks points with itself in the C# (`point.AddQuest(this)`). The
  marker is only map UI, so `fur_coat.rs` does not store it.
- `FurCoat` needs `int[] FurCoatCoordCols/Rows` plus two scalars, more than `RelicInst::state: [i32; 6]`; it packs two
  coordinates per slot (see `port/notes/relics-event-a.md`). A `Vec<i32>` slot on `RelicInst` would be cleaner.
