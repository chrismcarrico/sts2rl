# Notes: events-b

All 32 events are ported. Tests: `crates/sts2/tests/pkg_events_b.rs` (`Wellspring` is tested in `events_basic.rs`).
Review: `port/review/content-events.md` (HIGH finding on combat-layout events, fixed; LOW on Wongo's badge, left;
its "Verdicts" section confirms the other items the porter had marked as unsure).

## Helpers (`crates/sts2-content-events/src/helpers_events_b.rs`)

- `hp_loss`: `CreatureCmd.Damage(ctx, Owner.Creature, x, Unblockable | Unpowered, null, null)`.
- `potions`: `Owner.Potions` (non-empty slots in slot order) with the slot index.
- `valid_relics`: `player.Relics.Where(r => r.IsTradable)` (`RanwidTheElder`, `RelicTrader`).

## Instance fields

`run` replays from the start of the event whenever a choice is answered, so fields that are only used inside one
visit are locals of `run` (`SlipperyBridge`, `TabletOfTruth`, `StoneOfAllTime`, `WelcomeToWongos`,
`TheFutureOfPotions`). `RelicTrader` keeps `_ownedRelics` / `_newRelics` in `event::state` because `CalculateVars`
creates them before `run`.

## Deliberate deviations and decisions

- **`WelcomeToWongos`**: profile progress is taken as 0, so the badge branch is unreachable (see the core request).
- **`PunchOff` / `TheLanternKey`** declare their `LayoutType` / `CanonicalEncounter` through
  `EventBehavior::combat_layout_encounter`, so the enemies' HP is rolled at room entry as in the C#.
- **`CanRemovePotions`** (`RanwidTheElder`, `StoneOfAllTime`, `TheFutureOfPotions`): set to false in
  `before_event_started`, restored in `on_event_finished`.
- **Death inside an event.** `SlipperyBridge.HoldOn` and `TabletOfTruth.Decipher` return before the next page once
  the player is dead (`event::choose_option` makes the same check itself). Draws that precede that page are still taken.
- **`WarHistorianRepy`**: `ExtraFields.FreedRepy` (read only by a background VFX) and `PlayerCmd.CompleteQuest`
  (map-point history) are dropped. Multiplayer branches are dropped.
- **`SlipperyBridge`**: `RandomCardToLose.Title` would throw on an empty deck in the C#; the port asserts.
- **`TheFutureOfPotions`** without potions (only reachable with `debug_enter_event`): the C# sets a page without
  options, which marks the event finished; the port finishes it the same way.

## C# oddities kept

- `RelicTrader`: all three new relics leave the grab bag even though one is obtained.
- `TheFutureOfPotions`: building the first option rolls a card type for **every** potion in the belt, in slot order.
- `StoneOfAllTime`: `Rng.NextInt(100)` after Lift / Push is an unused draw, kept.
- `PunchOff`: `Gold` is rolled in `CalculateVars` and never used by an option.
- `WelcomeToWongos`: the featured relic is pulled (and lost from the bag) when the options are generated, bought or not.
- `ZenWeaver`: the two removal options pay *after* the removal; `IsAllowed` reads the canonical `EmotionalAwarenessCost`.
- `SunkenStatue.DiveIntoWater` and `ThisOrThat.Plain` order: gold then damage / damage then gold, as written.
- `SpiritGrafter.Rejection` upgrades before it damages.
- `Reflections.TouchAMirror` builds the upgradable list after the downgrades, so a card that was just downgraded can
  be upgraded again.
