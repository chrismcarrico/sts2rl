# Notes: relics-event-a

All 75 classes are ported (74 relics, 1 power). Tests: `crates/sts2/tests/pkg_relics_event_a.rs`.
Review: `port/review/content-relics-ev.md` (one LOW, Lord's Parasol with a full potion belt, fixed; its "Verdicts"
list confirms every item the porter had marked as unsure and the oddity list below).

## Non-obvious state encodings

| Class | Slot | Meaning |
|---|---|---|
| `BoneTea` / `EmberTea` | `state[COMBATS_USED]` | combats used; the C# `CombatsLeft` field counts down from 1 / 5 |
| `DustyTome` | `state[ANCIENT_CARD]` (`shared::relics::dusty_tome`) | `AncientCard` as `CardId as i32 + 1` (0 = null); preset by the Darv event through `with_relic_state` |
| `FurCoat` | `state[ACT_INDEX_PLUS_ONE]` | `FurCoatActIndex + 1` |
| `FurCoat` | `state[COORD_COUNT_PLUS_ONE]` | 0 = `FurCoatCoordsSet` false, else coordinate count + 1 |
| `FurCoat` | `state[COORDS..]` | coordinates, two per slot |
| `GoldenCompass` | `state[GOLDEN_PATH_ACT_PLUS_ONE]` | `GoldenPathAct + 1` |
| `MawBank` | `state[HAS_ITEM_BEEN_BOUGHT]` | `HasItemBeenBought` |
| `MusicBox` | `state[0]`, `state[1]` | `_wasUsedThisTurn`, `_cardBeingPlayed` (`CardUid.0 + 1`) |

`helpers_relics_event_a::enchant_with_clone_of` is `Enchantment.MutableClone()` + `CardCmd.Enchant(clone, card, clone.Amount)`
(`ArchaicTooth`, `Claws`): the engine creates the enchantment fresh and the helper copies the original's `state` /
`disabled` onto it. Identical unless an enchantment's `on_enchant` depends on its own instance fields (none does).

## Deliberate deviations and decisions

- `DustyTome.after_obtained` runs `SetupForPlayer` itself when `ANCIENT_CARD` is unset, i.e. for a tome obtained
  outside Darv, where the C# would throw on a null `AncientCard`.
- `GoldenCompass.after_obtained` regenerates the map only in a run (`cx.in_run()`).
- `FurCoat`: `new Rng(Owner, Id)` is `Rng::new(seed + deterministic_hash_code(slug))` (player slot 0). The map-point
  quest marker is not stored (see the core request).
- `Kaleidoscope`: `UnlockState.CharacterCardPools...StableShuffle(Niche)` uses the five character pools in `ModelId`
  order (Defect, Ironclad, Necrobinder, Regent, Silent) minus the owner's. `is_allowed_at_neow` is `true`.
- `MawBank`: `Owner.RunState.BaseRoom == room` is `run().room_type == room.room_type`. A sandbox combat counts as the
  base room.
- `MassiveScroll` is multiplayer-only (`IsAllowed => Players.Count > 1`); `AfterObtained` is ported literally.

## Things in the C# that look like bugs or are odd (ported as written)

- `BingBong`: `_cardsToSkip` is filled but never consulted (the copy is added with `clonedBy: this`, so the nested
  `AfterCardChangedPiles` call stops before reaching it); the field is dropped.
- `FakeStrikeDummy`: the `dealer != Owner.Creature && cardSource.Owner != Owner` guard can only be true for another
  player's card and is dropped.
- `FakeOrichalcum.BeforeSideTurnEnd` has no participants check (it relies on `_shouldTrigger`).
- `MusicBox._cardBeingPlayed` is not cleared at combat end (only `_wasUsedThisTurn` is).
- `FresnelLens`: a reward card it enchanted is enchanted again by `TryModifyCardBeingAddedToDeck` when picked if
  `CardCmd::can_enchant` allows it.
- `Claws` passes `Owner.PlayerRng.Transformations` to `CardCmd.Transform`, but every transformation has a fixed
  replacement, so the stream is never drawn from.
