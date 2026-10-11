# Notes: relics-run

54 files: 54 done (53 relics + `ReptileTrinketPower`, which was already done by `temporary_power!`), 0 blocked.
Tests: `crates/sts2/tests/pkg_relics_run.rs` (59 tests). Engine disagreements found while porting are in
`port/core_requests/relics-run.md`.

## Helpers (`sts2-content-relics/src/helpers_relics_run.rs`)

| Function | C# |
|---|---|
| `is_before_act3_treasure_chest(g)` | `RelicModel.IsBeforeAct3TreasureChest` (`TotalFloor < 41`; the 38 of multiplayer is dropped) |
| `is_combat_room(room_type)` | `RoomType.IsCombatRoom()` |
| `current_room_is_combat(g)` | `Owner.RunState.CurrentRoom is CombatRoom` = `g.combat.is_some()` (true through the reward screen, also in a sandbox fight) |
| `upgrade_valid_cards`, `replace_with_upgraded_clone` | `EggRelicHelper.UpgradeValidCards`, `CloneCard` + `CardCmd.Upgrade` + `CardCreationResult.ModifyCard` |
| `egg_modify_card_being_added` | the three eggs' `TryModifyCardBeingAddedToDeck` (Molten Egg alone has the `CurrentUpgradeLevel >= 1` guard) |
| `apply_power_on_combat_room` | shared body of Vajra / Oddly Smooth Stone / Bronze Scales / Gorget |

## Slots other packages read or write

| Class | Slot | Meaning |
|---|---|---|
| `Girya` | `state[girya::TIMES_LIFTED]` | `TimesLifted`; `LiftRestSiteOption.OnSelect` increments it through `on_rest_site_option` |
| `LastingCandy` | `state[COMBATS_SEEN]` | `CombatsSeen` |
| `LavaLamp` | `state[TOOK_DAMAGE_THIS_COMBAT]` | `TookDamageThisCombat` |
| `VenerableTeaSet` | `state[GAIN_ENERGY_IN_NEXT_COMBAT]` | `GainEnergyInNextCombat` |

## Dropped (presentation only)

- `Flash()`, `Status = ...`, `InvokeDisplayAmountChanged` everywhere.
- `AfterModifyingRewards` (AmethystAubergine), `AfterModifyingGoldGained` (BowlerHat), `AfterCombatEnd` (BeltBuckle:
  `RefreshStatus`), `AfterRoomEntered` (Pantograph, RegalPillow, StoneCalendar: status), `AfterRestSiteHeal`
  (RegalPillow), `AfterSideTurnStart` / `AfterCombatEnd` (StoneCalendar), `ModifyExtraRestSiteHealText`
  (RegalPillow, TinyMailbox: button text).
- `_isActivating` / `DoActivateVisuals` of LastingCandy and StoneCalendar: `display_amount` reports the
  non-activating value (`CombatsSeen % 2`; the turn number, `None` from turn 7 on or outside combat).
- `CardCmd.Preview*`, the enchant VFX node of RoyalStamp, the heal VFX of EternalFeather.
- `Cauldron`: the `TestMode.IsOn` fixed potion list (the `IsOff` branch is ported).

## Unsure / worth a second look

- **LastingCandy `IsAllowed`**: the `Ironclad && UnlockState.NumberOfRuns == 0` exclusion is not ported (the engine
  plays with everything unlocked; there is no unlock state to ask).
- **LastingCandy `o.originalCard.Id`**: the engine's reward list holds the current (possibly modified) cards, not
  `originalCard`. Only a non-late `TryModifyCardRewardOptions` listener that swaps a card for one with a different
  id and runs before Lasting Candy could make the two differ; none exists in this package.
- **LastingCandy + DingyRug**: see core request 2 (candidate Powers lack the colorless pool in the engine).
- **LastingCandy single-rarity pool**: the C# `CardCreationOptions(customPool, ...)` constructor throws if all
  candidate Powers share one rarity and odds are not Uniform; the engine does not assert. Unreachable with the
  character pools.
- **LavaLamp `CurrentRoom is CombatRoom`**: mapped to `g.combat.is_some()`. During an event's rewards after
  `EnterCombatWithoutExitingEvent` the combat still exists when rewards are offered, as in C#; a card reward offered
  by an event with no combat is left alone, as in C#.
- **LavaLamp `AfterRoomEntered`** resets the flag on *every* room (no `CombatRoom` check in the C#) - ported as is.
- **MoltenEgg vs the other eggs**: only Molten Egg skips already upgraded cards in `TryModifyCardBeingAddedToDeck`
  (irrelevant today because `IsUpgradable` is false for an upgraded card; kept literally).
- **Eggs return "modified" even when nothing was upgraded** (`TryModifyCardRewardOptionsLate` returns `true`
  unconditionally) - ported as is, so `AfterModifyingCardRewardOptions` listeners see them as modifiers.
- **SlingOfCourage** checks `room.RoomType == Elite` without `is CombatRoom` - ported as is.
- **Pantograph** `BeforeCombatStart` reads `CurrentRoom.RoomType`; mapped to `cx.combat().room_type`.
- **Planisphere** reads `RunState.CurrentMapPoint`; outside a run (sandbox) it does nothing. `Sim::debug_enter_event`
  does not move on the map, so the point type seen there is the previously visited one.
- **RegalPillow** `creature.PetOwner == Owner`: pets only exist in combat, so the pet half is
  `combat.pets.contains(creature)`.
- **RoyalStamp**: the candidate list is shuffled with `Rng.Niche` (`UnstableShuffle`) even though the selection
  screen re-sorts it; the shuffled order only matters when the selection auto-resolves (`cards.Count <= MinSelect`).
- **GnarledHammer / Kifuda** prefs: `(Enchant, 0, N)` with `Cancelable = false`, `RequireManualConfirmation = true`.
- **Enchantments are still stubs** (`Sharp`, `Adroit`, `Momentum`, `RoyallyApproved`, `Swift` in `misc`): their
  `CanEnchant` card-type rules are not live yet, so the selection lists are wider than in the game. Tests only assert
  the enchantment id and amount written to the chosen cards.
- **Potions are still stubs**: BeltBuckle / ReptileTrinket tests use `BlockPotion` only to fire the potion hooks.

## Things in the C# that look like bugs (ported as they are)

- `MerchantPotionEntry.RestockAfterPurchase` builds a blacklist of the potions on sale and then ignores it
  (`FillSlot(Array.Empty<PotionModel>())`), and prices the new potion twice (core request 3).

## Testing notes for the next run-layer package

- Relics whose pickup raises a choice are obtained through a rigged treasure chest: set
  `run.shared_bag.deques` to the wanted relic for every rarity, turn the reachable map points into `Treasure`, travel,
  `Select { idx: 0 }` (`obtain_from_treasure` in the test file). The rest-site DIG uses `run.player_bag` the same way.
- A combat is won from a real root (so rewards follow) by killing all but one enemy with `CreatureCmd::kill_all`
  through `with_cx`, setting the last one to 1 HP and playing an attack (`win_combat`).
- `run.unknown_odds[0] = 1.0` forces an Unknown point to roll a monster room.
