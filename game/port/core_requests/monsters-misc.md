# Core requests: monsters-misc

Each blocked file carries `// BLOCKED(core): <id>` at the missing spot.

## 1. `encounter-instance-state` — blocks `BattlewornDummyEventEncounter`

C# members: `BattlewornDummyEventEncounter.Setting` (set by the `BattlewornDummy` event *before* the combat starts:
`StartCombat(DummySetting.SettingN)`) and `.RanOutOfTime` (written by `BattlewornDummyTimeLimitPower`, read by the
event when it resumes after the combat).

`Combat::encounter_state` is the natural home, but the `Combat` is created (zeroed) inside
`combat::start_combat`, right before `generate_monsters` is called, so an event cannot put anything there, and
`run::event::enter_combat(cx, encounter, extra_rewards, should_resume)` has no parameter for it.

Wanted: a way to hand initial encounter state to the combat, e.g.

```rust
pub fn enter_combat_with(cx: &mut Cx, encounter: EncounterId, state: [i32; 4], extra_rewards: Vec<Reward>, should_resume: bool) -> R;
// start_combat copies `state` into `Combat::encounter_state` before `generate_monsters`
```

and a guarantee that `Combat::encounter_state` is still readable from `EventBehavior::resume`.

Classes affected: `BattlewornDummyEventEncounter` (blocked), `BattlewornDummyTimeLimitPower` (done; writes
`encounter_state[1]`), the `BattlewornDummy` event (another package).

Slots used (exported by `encounters/battleworn_dummy_event_encounter.rs`): `SETTING = 0` (0 none, 1..3),
`RAN_OUT_OF_TIME = 1`.

Current behaviour: `generate_monsters` reads `encounter_state[SETTING]`, which is always 0 at that point, and
panics with the C# message "Setting must be set!". The three `BattleFriend` monsters and the power are tested
with sandbox combats instead.

## 2. `encounter-gold-reward` — blocks `FakeMerchantEventEncounter`

C# members: `EncounterModel.MinGoldReward` / `MaxGoldReward`, overridden to `300` / `300` by
`FakeMerchantEventEncounter`. `run::rewards::encounter_gold_range(g, room_type)` derives the range from the room
type only (10..20 for a Monster room, x0.75 at the Poverty ascension).

Wanted: `EncounterBehavior::gold_reward_range(&self, g: &Game) -> Option<(i32, i32)>` (default `None` = room-type
range), consulted by `encounter_gold_range`. The Poverty multiplier lives inside the base `MinGoldReward` /
`MaxGoldReward` getters, so the override bypasses it: the range is a flat 300..300 at every ascension.

Current behaviour: the fight is complete; its gold reward would be 10..20 instead of 300.

## Not blocking: slot conventions for monsters owned by other packages

Two encounters set fields on monsters that other packages own and that export no slot constants yet. The
encounters define the indices locally; the monster ports must use the same ones (or export constants and the
encounters should switch to them):

| Encounter | Monster (package) | C# field | `MonsterInst::state` slot |
|---|---|---|---|
| `PunchOffEventEncounter` | `PunchConstruct` (monsters-underdocks) | `StartsWithFastPunch` | 0 |
| `PunchOffEventEncounter` | `PunchConstruct` | `StartingHpReduction` | 1 |
| `TunnelerNormal` | `Chomper` (monsters-hive) | `ScreamFirst` | 0 |

`MysteriousKnight : FlailKnight` delegates `graph` and the base `after_added_to_room` to
`monsters::flail_knight::FlailKnight` (monsters-glory, same crate). If FlailKnight ever gains hook overrides, the
`hooks!` block of `MysteriousKnight` has to repeat them.
