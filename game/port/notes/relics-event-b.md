# Notes: relics-event-b

62 classes: 60 done, 2 blocked (`NeowsBones`, `ToyBox`; see `port/core_requests/relics-event-b.md`).
Tests: `crates/sts2/tests/pkg_relics_event_b.rs` (66 tests, at least one per class).

## Deliberately dropped

- Everything that only sets `Status`, flashes or refreshes the counter: `PaelsFlesh` (BeforeCombatStart,
  BeforeSideTurnStart, AfterSideTurnStart, AfterCombatEnd), `PollinousCore.AfterCombatEnd`,
  `PaelsEye.BeforeCardPlayed`, `TheBoot.AfterModifyingHpLostAfterOsty`, all `IsActivating` /
  `DoActivateVisuals` pairs (`PaelsWing`, `PollinousCore`, `ToyBox`).
- `StoneHumidifier.ModifyExtraRestSiteHealText` (button text).
- `PaelsLegion.Skin` (cosmetic; rolled from a private `new Rng(Owner, Id)`, so no shared stream moves) and
  `_triggeredBlockLastTurn` (only picks the pet's sleep/wake animation).
- `SneckoEye._testEnergyCostOverride` (test mode only), `ScrollBoxes.GetCardPool`'s `TestMode.IsOn && Deprived`
  branch (non-test behaviour: the character's own pool).
- `SeaGlass.Title` / `Character` StringVar, `TouchOfOrobas` StringVars, `PaelsTooth.CardTitles`,
  `TeaOfDiscourtesy`/`WingedBoots`/`WongosMysteryTicket` writes to description-only vars (`Combats`, `Rooms`,
  `RemainingCombats`), `YummyCookie.IconBaseName` (uses `Rng.Chaotic`).
- `WhisperingEarring`'s approval / warning speech bubble.

## State slots

| Class | Slots |
|---|---|
| `PaelsEye` | 0 `_usedThisCombat`, 1 **inverted** `_wasOwnerPartOfLastPlayerTurn` (the C# field starts true) |
| `PaelsLegion` | 0 `_cooldown`, 1 `_affectedCardPlay` as play serial + 1 |
| `PaelsTears` | 0 `_hadLeftoverEnergy` |
| `PaelsTooth` | 0..5 `SerializableCards` as `uid + 1` of pile-less run copies, in list order |
| `PaelsWing` | 0 `RewardsSacrificed` |
| `PollinousCore` | 0 `TurnsSeen` |
| `PumpkinCandle` | 0 `KindleCount` |
| `SeaGlass` | 0 `CharacterId` as id + 1 (pub const, for Orobas) |
| `SilkenTress` | 0 `IsUsed` |
| `SilverCrucible` | 0 `TimesUsed`, 1 `TreasureRoomsEntered` |
| `SwordOfStone` | 0 `ElitesDefeated` |
| `TeaOfDiscourtesy` | 0 combats used = `1 - CombatsLeft` (the C# field starts at 1) |
| `ThrowingAxe` | 0 `_usedThisCombat` |
| `TouchOfOrobas` | 0 `StarterRelic`, 1 `UpgradedRelic` as id + 1 (pub consts, for Orobas) |
| `ToyBox` | 0 `CombatsSeen` |
| `VelvetChoker` | 0 `_cardsPlayedThisTurn` |
| `WingedBoots` | 0 `TimesUsed` |
| `WongosMysteryTicket` | 0 `CombatsFinished`, 1 `GaveRelic` |

## Unsure / judgement calls

- **`PaelsTooth`**: `List<SerializableCard>` does not fit `[i32; 6]` as data, so the relic keeps a pile-less
  run copy (`run::clone_card`) of each removed card alive in the card arena and stores its uid; the copy is
  what later enters the deck (`CardModel.FromSerializable`). The list holds at most `Cards` = 5 entries, so 6
  slots suffice. `SerializableCards.Remove(serializableCard)` removes the first *equal* entry in C#; with two
  identical cards that may be a different list position than the one rolled, which is unobservable.
  `floor_added` of the returned card is the floor it comes back on (C# keeps the serialized floor: UI only).
- **`PaelsEye.AfterObtained`**: `CombatManager.IsPartOfPlayerTurn(Owner)` is ported as "a combat object exists
  and its side is Player". Between a combat's end and its disposal the engine still has the combat, the C#
  manager may already have dropped `_state`; the value is overwritten at the next player turn start before
  it is read, so this cannot change behaviour.
- **`PaelsLegion`**: the cooldown is decremented every player turn and goes negative, as in C#. The C#
  `AfterSideTurnStart`/`AfterCardPlayed` dereference `GetPet<PaelsLegion>()` for the animation and would throw
  if the pet were missing; the port does not look the pet up.
- **`PaelsClaw`**: literally enchants *every* Goopy-enchantable deck card (the `cardsCount = 3` constant and
  the `Cards` var are not read by `AfterObtained`). Looks like a C# oddity; kept.
- **`TheBoot`**: `dealer != Owner.Creature && dealer != Owner.Osty` lets a *null* dealer through when there is
  no Osty (null == null). Kept literally; it also raises the HP loss of a partly blocked hit (1 -> 5).
- **`WingedBoots`**: `RunState.CurrentRoomCount > 1` (a room stacked on another) is ported as "the current
  combat was started by an event" (`run.after_combat == Some(AfterCombat::Event { .. })`), the only way the
  engine stacks rooms. `IsAllowed` (`Players.Count == 1`) is always true.
- **`PhialHolster`**: a null potion from `CreateRandomPotionsOutOfCombat` would throw in C# (`item.ToMutable()`);
  the port `expect`s. Cannot happen with the full potion pools.
- **`ScrollBoxes`**: `NextItem` on an exhausted common/uncommon list would throw in C# (`cardModel2.Id`); the
  port `expect`s. The unchosen bundle's cards stay allocated pile-less (as the C# leaves them to the GC); the
  same goes for the originals replaced by `SilkenTress` / `SilverCrucible` (`cardReward.ModifyCard`).
- **`NeowsBones`**: `ModelDb.Event<Neow>().AllPossibleOptions` is copied as a relic-id list
  (`NEOW_ALL_POSSIBLE_OPTIONS`) because the relics crate cannot see the events crate; it must be kept in sync
  with `neow.rs`.
- **`SeaGlass`**: only the Ironclad default is tested (see core request 3).
- **Display**: `display_amount` returns `None` where `ShowCounter` is false; `PaelsFlesh` approximates
  `Status == Normal` by "turn < 3".
- `PumpkinCandle` in a sandbox (`add_relic_silently`) has `KindleCount` 0 because `AfterObtained` did not run.

## Possible C# bugs (ported as written)

- `PaelsClaw` enchanting the whole deck instead of 3 cards (above).
- `TheBoot` null-dealer comparison (above).
- `PaelsTooth.AfterCombatEnd` sets `Status` from the count *before* removing the returned card (display only).
- `SilverCrucible`: `IsUsedUp` needs `TreasureRoomsEntered > 0` while `ShouldGenerateTreasure` needs `> 1`; only the
  first chest is ever suppressed, so the two conditions are consistent, just written differently.

## Test technique

Pickups that raise a choice are obtained through a real reward flow: `start_room_combat` (a run combat with
`AfterCombat::RoomRewards`), the relic pushed into `run.extra_rewards`, the enemies killed by Poison during the
`EndTurn` root, then the relic picked on the rewards screen, so every choice is answered through `sim.step`.

## Known fallout outside the package

`crates/sts2/tests/events_basic.rs::neow_offers_three_relics_and_grants_the_chosen_one` (not owned by this
package, left untouched) now fails: seed `NEOW1`, option 1 is `ScrollBoxes`, and the test asserts
`Context::Map` right after picking it. That held only while `ScrollBoxes` was a stub; the ported relic raises
its `ChooseABundle` choice first. Fix in the test: answer the bundle choice (`sim.step(Action::Select { idx: 0 })`)
in both `sim` and `again` before asserting the map context, or pick option 0 (`NeowsTorment`, no choice).
