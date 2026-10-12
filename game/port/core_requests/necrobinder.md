# Core requests: necrobinder

Nothing is blocked. Closed: `shared::doom`, `shared::reattach`, `shared::soul`, `PowerCmd::type_for_amount`,
`run::add_extra_reward`, the `TheScythe` Damage base (13 in `gen/cards.rs`), `Game::pet_owner_creature`,
`Game::is_osty_missing`, `Rng::take_random`, `CardCmd::transform_to`.

## Open

### `power-clone-instance`: `PowerModel.ClonePreservingMutability()` + `PowerCmd.Apply(PowerModel, ...)` on the clone

Class: `Misery`. The C# memberwise-clones each debuff of the target (keeping `_amount`, `Applier`, `Target`,
`_skipNextDurationTick`, `AmountOnTurnStart` and any plain fields; `DynamicVars` deep-copied; `_internalData`
re-initialised; `Owner` cleared) and applies the clone to another creature. `PowerInst::{data, card, cards, dec}` hold
both `InitInternalData` state (which must reset) and plain fields / per-instance var deltas (which must copy), and the
engine cannot tell them apart. `misery.rs` uses `PowerCmd::new_instance` + a copy of `applier`, `target`,
`skip_next_duration_tick`, `amount_on_turn_start`; the other slots start empty. Tracked as necrobinder LOW-1 in
`port/review/STATUS.md` (no content can observe it).
