# Core requests: monsters-glory

Nothing in this package is blocked. The items below are places where the port had to pick a convention the engine
could own instead; none of them changes gameplay today.

## 1. `status-intent-amount` — `Aeonglass`, `TestSubject`

C#: `new StatusIntent(WitherAmount)` / `new StatusIntent(BurningGrowlBurnCount)` with
`GetValueIfAscension(DeadlyEnemies, 2, 1)` / `(5, 3)`.

`Intent::Status(i32)` cannot hold an ascension value. Both classes build two graphs and pick one with
`g.has_ascension(Ascension::DeadlyEnemies)`. Wanted: `Intent::Status(Amt)` (like `SingleAttack` / `MultiAttack`).

## 2. `doom-disappear-instance` — `TestSubject`

C#: `public override bool ShouldDisappearFromDoom => Respawns >= 2;`

`MonsterBehavior::should_disappear_from_doom(&self)` has no `g` / `me`. The value is only read by `DoomPower.PlayVfx`
and nothing in the engine calls the trait method, so `TestSubject` keeps the default. Wanted if the method is ever
used: `fn should_disappear_from_doom(&self, g: &Game, me: CreatureId) -> bool`.

## 3. `cross-class-methods` — `Aeonglass`, `MagiKnight`, `TestSubject`, `StockPower`, `AdaptablePower`

Content classes in different crates call each other's public members here:

| Caller | Callee member | How it is ported |
|---|---|---|
| `Aeonglass` (monsters) | `Wither.FakeUpgrade()` (cards-shared, stub) | `helpers_monsters_glory::wither_fake_upgrade`: `state[0] += 1`, `Damage += 3` |
| `MagiKnight` (monsters) | `DampenPower.AddCaster(Creature)` (powers) | sets the caster's bit in `data[0..4]` (`helpers_monsters_glory::dampen_add_caster`) |
| `TestSubject` (monsters) | `AdaptablePower.DoRevive()` (powers) | clears `data[0]` |
| `AdaptablePower` (powers) | `TestSubject.TriggerDeadState()` (monsters) | `monster::set_move_immediate_by_id(g, owner, "RESPAWN_MOVE", true)` |
| `StockPower` (powers) | `Axebot.StockAmount` setter (monsters) | writes `state[0]` / `state[1]` of the created Axebot |

All of these are slot writes or a single engine call, which the brief allows; `Wither.FakeUpgrade` is the one that is
more than a setter. If the lead prefers it in `sts2_core::shared`:

```rust
/// `Wither.FakeUpgrade()`
pub fn fake_upgrade(g: &mut Game, card: CardUid);   // shared::wither
```

The cards-shared porter should use `state[0]` for `Wither._fakeUpgradeLevel` (title only) to stay consistent.

## 4. `run-extra-fields` — `TestSubject` (informational)

C#: `CombatState.RunState.ExtraFields.TestSubjectKills++` in `TriggerDeadState()`. The engine has no
`ExtraRunFields`; the counter only feeds the monster's displayed name, so it is dropped.
