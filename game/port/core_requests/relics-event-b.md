# Core requests: relics-event-b

All requests are closed: `rewards::offer_custom_unskippable` (`NeowsBones`), `rewards::wax_relic_reward` (`ToyBox`),
`RelicCmd::obtain_with_state` / `EventOption::with_relic_state` with the layouts in `shared::relics::{sea_glass,
touch_of_orobas}`, `CardDef::can_be_generated_by_modifiers`, `CardPoolId::is_colorless()`, `is_allowed_at_neow`
delegating to `is_allowed`, `CardCmd::transform_to_random`. Package-local helpers:
`crates/sts2-content-relics/src/helpers_relics_event_b.rs`.
