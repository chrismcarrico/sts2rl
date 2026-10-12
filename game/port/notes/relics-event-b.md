# Notes: relics-event-b

All 62 classes are ported. Tests: `crates/sts2/tests/pkg_relics_event_b.rs`. Review:
`port/review/content-relics-ev.md` (no finding in this package; its "Verdicts" list confirms every item the porter had
marked as unsure).

## Non-obvious state encodings

| Class | Slots |
|---|---|
| `PaelsEye` | 0 `_usedThisCombat`, 1 **inverted** `_wasOwnerPartOfLastPlayerTurn` (`WAS_NOT_PART_OF_LAST_PLAYER_TURN`; the C# field starts true) |
| `PaelsLegion` | 0 `_cooldown`, 1 `_affectedCardPlay` |
| `PaelsTooth` | `SerializableCards` as `uid + 1` of pile-less run copies, in list order (`shared::relics::paels_tooth::{MAX_CARDS, stored}`) |
| `SeaGlass` | `CHARACTER_ID` (`shared::relics::sea_glass`), preset by Orobas |
| `TouchOfOrobas` | `STARTER_RELIC`, `UPGRADED_RELIC` (`shared::relics::touch_of_orobas`), preset by Orobas |

## Deliberate deviations and decisions

- **`PaelsTooth`**: `List<SerializableCard>` does not fit `[i32; 6]` as data, so the relic keeps a pile-less run copy
  of each removed card alive in the card arena and stores its uid; the copy is what later enters the deck.
- **`WingedBoots`**: `RunState.CurrentRoomCount > 1` (a room stacked on another) is "the current combat was started by
  an event" (`run.after_combat == Some(AfterCombat::Event { .. })`), the only way the engine stacks rooms.
- **`NeowsBones`**: `ModelDb.Event<Neow>().AllPossibleOptions` is copied as a relic-id list
  (`NEOW_ALL_POSSIBLE_OPTIONS` in `neows_bones.rs`) because the relics crate cannot import the events crate; it must be
  kept in sync with `neow.rs` (the review found it in sync).
- **`PhialHolster` / `ScrollBoxes`** `expect` where the C# would throw (null potion; exhausted common/uncommon list).
- **`PaelsLegion`**: the C# dereferences `GetPet<PaelsLegion>()` for the animation and would throw if the pet were
  missing; the port does not look the pet up. The cooldown goes negative, as in C#.
- **`PaelsFlesh.display_amount`** approximates `Status == Normal` (display only).

## Possible C# bugs (ported as written)

- `PaelsClaw` enchants *every* Goopy-enchantable deck card (the `cardsCount = 3` constant and the `Cards` var are not
  read by `AfterObtained`).
- `TheBoot`: `dealer != Owner.Creature && dealer != Owner.Osty` lets a null dealer through when there is no Osty.
- `SilverCrucible`: `IsUsedUp` needs `TreasureRoomsEntered > 0` while `ShouldGenerateTreasure` needs `> 1`.
