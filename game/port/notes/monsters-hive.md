# Notes: monsters-hive

All 61 classes are ported (26 monsters, 15 powers, 20 encounters). The three Decimillipede segments share the abstract
`DecimillipedeSegment`, ported in `crates/sts2-content-monsters/src/helpers_monsters_hive.rs` (`segment_graph`,
`segment_after_added_to_room`). Tests: `crates/sts2/tests/pkg_monsters_hive.rs`.
Review: `port/review/content-monsters-ud-hive.md` (no finding in this package; its "Verdicts" list confirms every item
the porter had marked as unsure and the oddity list below).

## Where things live

- Stun moves passed to `CreatureCmd.Stun(creature, move, next)` are registered by name in
  `helpers_monsters_hive::register`; the names are constants in `sts2_core::shared::hive`
  (`BOWLBUG_ROCK_DIZZY_MOVE`, `TUNNELER_STILL_DIZZY_MOVE`, `SLUMBERING_BEETLE_WAKE_UP_MOVE`).
- Monster state slots that powers write (`tunneler.GetStunned()`, `louseProgenitor.Curled = true`, ...) are constants
  in `sts2_core::shared::hive`; `SlumberingBeetle.WakeUpMove`'s body is `shared::hive::slumbering_beetle_wake_up_move`.
  Slots only the monster itself uses are constants in its file (`SEGMENT_STARTER_MOVE_IDX` in the helper file,
  `tough_egg::{HATCHED, IS_HATCHED}`, ...).
- `ThievingHopper` steals through `shared::swipe::steal` (`Target` is `PowerInst::target`, `StolenCard` is
  `PowerInst::card`; the deck copy leaves the deck but stays allocated).
- `KnowledgeDemon.ChooseCurse` calls `card_b(id).on_chosen`; its two option cards are created with
  `combat::create_card` and never put in a pile, as in the C#.

## Dropped (presentation)

- `Ovicopter.AfterAddedToRoom` / `BeforeRemovedFromRoom`, `ThievingHopper.BeforeRemovedFromRoom` (SFX loops),
  `KnowledgeDemon.BeforeRemovedFromRoom` (music), `HardToKillPower.AfterModifyingDamageAmount` (`Flash()`).
- `TenderPower` passes `silent: true` to `PowerCmd.Apply` in the C#; the engine has no such flag (presentation).

## Deliberate deviations and decisions

- `PersonalHivePower` always creates the Dazed for the player (`CreateCard<Dazed>(dealer.Player)` in C#).
- `ToughEgg.after_added_to_room`'s `IS_HATCHED` branch is unreachable (nothing sets it before the egg is added); it
  is ported literally.
- `Ovicopter.LayEggsMove` without an encounter lays nothing, as `CombatState.Encounter?.Slots` is null in the C#.
- `Exoskeleton` / `Myte` need a slot name; see the open core request about sandbox combats.

## C# oddities kept

- `TheObscura`'s Wail state id is `"SAIL_MOVE"`.
- `BowlbugRock`: a fully blocked Headbutt sets `IsOffBalance` (via `ImbalancedPower`) *during* the move, and the move
  then stuns itself with `DizzyMove`; the `DIZZY_MOVE` graph state behind `POST_HEADBUTT` is never reached in normal play.
- `CrabRagePower.AfterDeath` does not look at `wasRemovalPrevented`.
- `EscapeArtistPower` never reaches 0; the hopper escapes because its move graph ends in `ESCAPE_MOVE`.
- `HatchPower` is display only; `ToughEgg` hatches because `HATCH_MOVE` is its first move.
- `Myte` never adds `INIT_MOVE` to its state list (it is only the initial state).
- `VitalSparkPower.AfterRemoved` returns early when the owner has already left combat, so Tainted is only cleared when
  the power is removed from a living owner.
