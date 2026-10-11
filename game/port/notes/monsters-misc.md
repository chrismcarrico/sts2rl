# Notes: monsters-misc

20 files ported in this pass: 18 done, 2 blocked (`BattlewornDummyEventEncounter`, `FakeMerchantEventEncounter`;
see `port/core_requests/monsters-misc.md`). Tests: `crates/sts2/tests/pkg_monsters_misc.rs`.

## Blocked (partial behaviour is live; `ported()` returns false)

| File | Missing | What it does meanwhile |
|---|---|---|
| `encounters/battleworn_dummy_event_encounter.rs` | encounter state settable before the combat starts | panics "Setting must be set!" (the C# throw for `DummySetting.None`) |
| `encounters/fake_merchant_event_encounter.rs` | `MinGoldReward` / `MaxGoldReward` override (300) | spawns the merchant; gold reward range is the room default |

## Dropped (presentation)

- `FakeMerchantMonster.ShowDialogueForMove` / `GetLinesForMove` (speech bubbles, `Rng.Chaotic`).
- `SetupSkins`, `GenerateAnimator`, `IsHealthBarVisible`, `Title` overrides everywhere.
- `BattlewornDummyEventEncounter.SaveCustomState` / `LoadCustomState` (save files).
- `TheAdversaryMkTwo.FlameBeamStatusCount` is declared but never read in C#.

## Decisions and places I was unsure

- **`MysteriousKnight`** has no moves of its own: `graph` is FlailKnight's (another package, still a stub when this
  was written, so the knight currently performs the placeholder move). Its own `AfterAddedToRoom` (Strength 6,
  Plating 6) is tested; the move-sequence test for this monster is the "same graph object as FlailKnight" assertion,
  so its real moves are only as tested as FlailKnight's.
- **`PunchOffEventEncounter`, `TunnelerNormal`** write `Spawn::with` slots of monsters owned by other packages
  (table in the core-requests file). Nothing checks that those ports read the same slots.
- **`TheAdversaryMkOne.AfterAddedToRoom`** applies Artifact with amount `0m`; `PowerCmd.Apply` ignores a zero amount,
  so it starts without Artifact (kept literally).
- **`new MoveState(id, move)` without intents** (`BattleFriendV*`, `Byrdpip`, `PaelsLegion`): an empty intent list.
- **`BattlewornDummyTimeLimitPower`** records `RanOutOfTime` in `Combat::encounter_state[1]` when the combat's
  encounter is `BattlewornDummyEventEncounter`, then escapes. Whether the event can still read that after the combat
  is part of the core request.
- **`Byrdpip`, `PaelsLegion`** are pets (added by relics of other packages); tested by adding them with `OstyCmd::add_pet`.
- `FakeMerchantMonster`: `AddBranch(enrage, 3, MoveRepeatType.CannotRepeat)` is the `(state, cooldown, repeatType)`
  overload, i.e. a cooldown of 3 moves.

## Engine observations

- Sandbox combats started from a monster list have no encounter, so `Creature.SlotName` is always null there.
