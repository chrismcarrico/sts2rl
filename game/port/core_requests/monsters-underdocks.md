# Core requests: monsters-underdocks

Nothing is blocked. Closed: `after_attack` receives `&mut AttackCommand`, so `SuckPower` prunes the command's own
results; `shared::monsters::lagavulin_matriarch` holds the members `AsleepPower` uses.

## Open (no gameplay effect)

- **`monster-should-disappear-from-doom-args`** (`WaterfallGiant`): C#
  `ShouldDisappearFromDoom => !Creature.HasPower<SteamEruptionPower>()`. `MonsterBehavior::should_disappear_from_doom(&self)`
  takes no `g` / `me`, so the override is not written. The property is read only by `DoomPower.PlayVfx` (presentation)
  and the engine never consults it.
