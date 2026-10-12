# Notes: necrobinder

All 128 classes are ported. Tests: `crates/sts2/tests/pkg_necrobinder.rs`. Review: `port/review/content-necrobinder.md`
(2 LOW, unreachable; its "Verdicts" table confirms every item the porter had marked as unsure and the oddity list below).

## Dropped (presentation)

- `DoomPower.PlayVfx` is the only C# caller of `Monster.OnDieToDoom()` and `ShouldDisappearFromDoom`, so neither is
  consulted by `shared::doom::doom_kill`.

## Deliberate deviations and decisions

- **`Misery` power clones** (`ClonePreservingMutability`): a fresh instance with `applier`, `target`,
  `skip_next_duration_tick` and `amount_on_turn_start` copied and the scratch slots empty (review LOW-1; open core
  request `power-clone-instance`). The C# clone also carries `_amount == item.Amount` while `BeforeApplied` runs; here
  it is 0 until applied.
- **`Spur`**: `CreatureCmd.Heal(Owner.Osty, ..)` is skipped when there is no Osty at all; the C# would dereference
  null there (review LOW-2).
- **`ForbiddenGrimoirePower`** does nothing in a sandbox combat (`!cx.in_run()`: no room to hold the reward).
- **`TheScythe`**: `CurrentDamage` is not stored separately; it is always `13 + IncreasedDamage` (`state[0]`) and is
  mirrored into the `Damage` var. `after_created` still sets 13, which is redundant now that the table base is 13.
- **`ReattachPower.after_death`**: `SetMoveImmediate(segment.DeadState)` is a lookup of `"DEAD_MOVE"` in the owner's
  graph (defined by `helpers_monsters_hive::segment_build`); the `if let Some` fallback around it is dead code.
- **`Seance`** writes `TransformTo<Soul>` out (`combat::create_card` + `CardCmd::transform`).
- **`GlimpseBeyond` / `LegionOfBone`** are multiplayer-only but ported literally.

## C# oddities kept as they are

- `BoneShards` gives no block at all when Osty is missing (the block is inside the Osty check).
- `SicEm` applies `SicEmPower` even without Osty; its own hit never triggers the summon (power applied after).
- `Snap` / `SculptingStrike` offer their keyword choice even when the attack did nothing.
- `RightHandHand` compares the played card's `Resources.EnergyValue`, so a card made free this turn does not bring it back.
- `DoomPower`: only the first doomed creature on the side performs the kill, for all doomed creatures at once;
  `GetDoomedCreatures` does not filter out dead creatures. The player-side turn end passes only the player as
  participant, so Doom on Osty never triggers its own kill.
- `Fetch.HasBeenPlayedThisTurn` compares card instances: a second copy still draws.
