# Notes: relics-run

All 54 classes are ported. Tests: `crates/sts2/tests/pkg_relics_run.rs`. Review: `port/review/content-relics-cr.md`
(no findings; its "Verdicts" table confirms every item the porter had marked as unsure).

## Helpers (`crates/sts2-content-relics/src/helpers_relics_run.rs`)

| Function | C# |
|---|---|
| `is_combat_room(room_type)` | `RoomType.IsCombatRoom()` |
| `current_room_is_combat(g)` | `Owner.RunState.CurrentRoom is CombatRoom` = `g.combat.is_some()` (true through the reward screen, also in a sandbox fight) |
| `upgrade_valid_cards`, `replace_with_upgraded_clone` | `EggRelicHelper.UpgradeValidCards`, `CloneCard` + `CardCmd.Upgrade` + `CardCreationResult.ModifyCard` |
| `egg_modify_card_being_added` | the three eggs' `TryModifyCardBeingAddedToDeck` (Molten Egg alone has the `CurrentUpgradeLevel >= 1` guard) |
| `apply_power_on_combat_room` | shared `AfterRoomEntered` body of the "start each combat with N of a power" relics |

`RelicModel.IsBeforeAct3TreasureChest` is `run::is_before_act3_treasure_chest` in the core.

## Slots other packages read or write

| Class | Slot | Meaning |
|---|---|---|
| `Girya` | `state[girya::TIMES_LIFTED]` | `TimesLifted` (the Lift rest-site option increments it) |
| `LastingCandy` | `state[COMBATS_SEEN]` | `CombatsSeen` |
| `LavaLamp` | `state[TOOK_DAMAGE_THIS_COMBAT]` | `TookDamageThisCombat` |
| `VenerableTeaSet` | `state[GAIN_ENERGY_IN_NEXT_COMBAT]` | `GainEnergyInNextCombat` |

## Dropped (presentation only)

- Hooks whose body is only Flash/Status/button text carry `// DROPPED(Hook)` in the files (`AmethystAubergine`,
  `BowlerHat`, `RegalPillow`, `StoneCalendar`, ...).
- `Cauldron`: the `TestMode.IsOn` fixed potion list (the `IsOff` branch is ported).

## Deliberate deviations and decisions

- **`LastingCandy.is_allowed`**: the C# `Ironclad && UnlockState.NumberOfRuns == 0` exclusion is not ported (the engine
  plays with everything unlocked; there is no unlock state to ask). It differs from the game only on a profile's
  first-ever Ironclad run. Not listed in `port/review/STATUS.md`.
- **`LastingCandy` `o.originalCard.Id`**: the engine's reward list holds the current (possibly modified) cards, not
  `originalCard`; no non-late listener changes a reward card's id before Lasting Candy runs.
- **`LastingCandy` single-rarity pool**: the C# `CardCreationOptions(customPool, ...)` constructor throws if all
  candidate Powers share one rarity and odds are not Uniform; the engine does not assert. Unreachable with the
  character pools.
- The `NOTE(core relics-run#2)` comment in `lasting_candy.rs` is stale: the engine hands the hook the options Dingy Rug
  already modified.
- **`LavaLamp` `CurrentRoom is CombatRoom`** is `g.combat.is_some()` (the combat is disposed when the room is left).

## C# behaviour kept literally

- `LavaLamp.AfterRoomEntered` resets the flag on *every* room (no `CombatRoom` check).
- Only Molten Egg skips already upgraded cards in `TryModifyCardBeingAddedToDeck` (`skip_upgraded`).
- The eggs return "modified" from `TryModifyCardRewardOptionsLate` even when nothing was upgraded.
- `SlingOfCourage` checks `room.RoomType == Elite` without `is CombatRoom`.
- `RoyalStamp` shuffles its candidate list with `Rng.Niche` although the selection screen re-sorts it.
- `MerchantPotionEntry.RestockAfterPurchase` builds a blacklist of the potions on sale and then ignores it
  (`FillSlot(Array.Empty<PotionModel>())`); the engine reproduces that.
