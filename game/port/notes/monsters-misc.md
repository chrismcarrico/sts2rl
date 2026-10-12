# Notes: monsters-misc

All classes are ported. Tests: `crates/sts2/tests/pkg_monsters_misc.rs`. Review:
`port/review/content-powers-overgrowth.md` (no finding in this package; its "Verdicts" table confirms every item the
porter had marked as unsure).

## State layout

- `BattlewornDummyEventEncounter`: `Combat::encounter_state[SETTING]` (0 none, 1..3; set by the `BattlewornDummy` event
  through `event::enter_combat_with`) and `[RAN_OUT_OF_TIME]` (written by `BattlewornDummyTimeLimitPower`).
  `generate_monsters` panics with the C# message "Setting must be set!" for setting 0.
- `PunchOffEventEncounter` and `TunnelerNormal` write `Spawn::with` slots of monsters owned by other packages
  (`PunchConstruct.StartsWithFastPunch` slot 0, `StartingHpReduction` slot 1; `Chomper.ScreamFirst` slot 0), repeating
  the slot numbers as local constants. The review checked that they agree with `punch_construct.rs` / `chomper.rs`.

## Decisions

- `MysteriousKnight : FlailKnight` delegates `graph` and the base `after_added_to_room` to
  `monsters::flail_knight::FlailKnight`, then applies Strength 6 and Plating 6. If `FlailKnight` ever gains hook
  overrides, `MysteriousKnight` has to repeat them.
- `FakeMerchantEventEncounter.gold_reward_range` returns a flat `(300, 300)`: the C# override bypasses the Poverty
  multiplier, which lives in the base getters.

## C# oddities kept

- `TheAdversaryMkOne.AfterAddedToRoom` applies Artifact with amount 0; `PowerCmd.Apply` ignores a zero amount, so it
  starts without Artifact.
