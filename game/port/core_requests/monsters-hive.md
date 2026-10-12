# Core requests: monsters-hive

Nothing is blocked. Closed: `shared::swipe::steal`, `CardBehavior::on_chosen`, `shared::hive` (slot constants, stun-move
names, `slumbering_beetle_wake_up_move`), `monster::next_state_id`, `monster::force_current_state`,
`monster::slot_name`, `impl Rem for Dec`.

## Open

- **Slot names outside `Encounter.Slots`.** `Creature::slot` is the index into the encounter's `Slots`, and
  `monster::slot_name` returns `None` for a negative index. `BowlbugsNormal`, `BowlbugsWeak` and
  `SlumberingBeetleNormal` pass slot names while `Slots` is empty, so those names are not kept. Nothing reads them for
  gameplay (see the observations in `port/review/content-monsters-ud-hive.md`).

Closed since: `SandboxCombat::Spawns { layout, spawns }` gives each monster a slot of `layout` and its `Spawn::with`
values, so `Exoskeleton` and `Myte` (conditional `INIT_MOVE` on `monster::slot_name`) can be fought outside their
encounters. `SandboxCombat::Monsters` still gives no slot (the C# throws for a null `SlotName` too).
