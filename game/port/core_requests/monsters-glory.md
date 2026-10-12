# Core requests: monsters-glory

Nothing is blocked. Closed: `Intent::Status` takes an ascension value (`Aeonglass`, `TestSubject` build one graph each);
`shared::wither::fake_upgrade` and `shared::dampen::add_caster` hold the cross-class members.

## Open (no gameplay effect)

- **`doom-disappear-instance`** (`TestSubject`): C# `ShouldDisappearFromDoom => Respawns >= 2`.
  `MonsterBehavior::should_disappear_from_doom(&self)` has no `g` / `me`, so `TestSubject` keeps the default. The value
  is only read by `DoomPower.PlayVfx` (presentation); nothing in the engine calls the trait method.
- **`run-extra-fields`** (`TestSubject` / `AdaptablePower`): `RunState.ExtraFields.TestSubjectKills++` is dropped; the
  engine has no such field and it only feeds the monster's displayed name.
