# Core requests: monsters-overgrowth

Nothing is blocked. Closed: `shared::monsters::ceremonial_beast` (slot, stun-move name, Beast Cry state id used by
`PlowPower`), `monster::slot_name` (`Wriggler`).

## Open (no gameplay effect)

- **`infested-spawn-wriggler`**: `InfestedPower` spawns each Wriggler with `combat::create_creature`, writes
  `state[0]` (`wriggler::START_STUNNED`, repeated as a local constant because the powers crate cannot import the
  monsters crate) and calls `CreatureCmd::add_created`. `PhrogParasiteElite.GetWrigglerSlotName(i)` is inlined there
  as a table of the four names. A `CreatureCmd::add_with(.., setup)` or a `shared` constant would remove the repeats.
- **`DebuffIntent(strong: true)`** (`ShrinkerBeetle`) is `Intent::Debuff`; the engine has a single Debuff intent
  (display only).
