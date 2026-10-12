# Core requests: events-b

Nothing is blocked. Closed: `Reward::upgrading_after_generated` (`TheFutureOfPotions`),
`EventBehavior::on_event_finished`, `shared::relics::is_tradable` + `RelicDef::spawns_pets`,
`CardCmd::transform_to_random` / `transform_to`, and `event::choose_option` aborting when the player died.

## Open

- **`profile-progress-wongo-points`** (`WelcomeToWongos`): the C# reads `SaveManager.Instance.Progress.WongoPoints`
  and writes `Owner.ExtraFields.WongoPoints`; 2000 accumulated points grant `WongoCustomerAppreciationBadge`. There is
  no player profile in the engine, so `welcome_to_wongos.rs` takes the progress as 0 (`progress_wongo_points()`) and the
  badge branch is unreachable. Tracked in `port/review/STATUS.md` (content-events, LOW, left).
