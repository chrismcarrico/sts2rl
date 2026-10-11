# Notes: relics-event-a

75 files: 71 done, 4 blocked (74 relics, 1 power). Blocked: `AlchemicalCoffer`, `DustyTome`, `GoldenCompass`,
`LordsParasol` (see `port/core_requests/relics-event-a.md`; each keeps its partial behaviour live and has a test).
Tests: `crates/sts2/tests/pkg_relics_event_a.rs` (80 tests; every class has at least one).

## Slots other classes may use

| Class | Slot | Meaning |
|---|---|---|
| `BoneTea` | `state[0]` `COMBATS_USED` | `CombatsLeft = 1 - COMBATS_USED` (the C# field starts at 1) |
| `EmberTea` | `state[0]` `COMBATS_USED` | `CombatsLeft = 5 - COMBATS_USED` (the C# field starts at 5) |
| `DustyTome` | `state[0]` `ANCIENT_CARD` | `AncientCard` as `CardId as i32 + 1` (0 = null) |
| `FakeHappyFlower` | `state[0]` `TURNS_SEEN` | `TurnsSeen` |
| `FakeVenerableTeaSet` | `state[0]` | `GainEnergyInNextCombat` |
| `FishingRod` | `state[0]` `COMBATS_SEEN` | `CombatsSeen` |
| `FurCoat` | `state[0]` | `FurCoatActIndex + 1` |
| `FurCoat` | `state[1]` | 0 = `FurCoatCoordsSet` false, else coordinate count + 1 |
| `FurCoat` | `state[2..6]` | coordinates, two per slot, each `col << 8 | row` in 16 bits |
| `GoldenCompass` | `state[0]` | `GoldenPathAct + 1` |
| `IronClub` | `state[0]` `CARDS_PLAYED` | `CardsPlayed` (saved; carries over combats) |
| `LavaRock` | `state[0]` `HAS_TRIGGERED` | `HasTriggered` |
| `MawBank` | `state[0]` | `HasItemBeenBought` |
| `BrilliantScarf`, `DiamondDiadem` | `state[0]` | `_cardsPlayedThisTurn` |
| `FakeOrichalcum` | `state[0]` | `_shouldTrigger` |
| `MusicBox` | `state[0]`, `state[1]` | `_wasUsedThisTurn`, `_cardBeingPlayed` (`CardUid.0 + 1`) |

`helpers_relics_event_a.rs`: `TRANSCENDENCE_UPGRADES` (`ArchaicTooth.TranscendenceUpgrades`, also read by `DustyTome`),
`enchant_with_clone_of` (`Enchantment.MutableClone()` + `CardCmd.Enchant(clone, card, clone.Amount)`),
`transform_to` (`CardCmd.TransformTo<T>`).

## Dropped (presentation / bookkeeping)

- `Flash`, `Status`, `InvokeDisplayAmountChanged`, VFX, waits, `CardCmd.Preview*` everywhere.
- `BigMushroom.AfterRoomEntered` / `Grow()` (scales the creature node).
- `Byrdpip.Skin` (rolled from a private `new Rng(Owner, Id)`; cosmetic).
- `ArchaicTooth.StarterCard` / `AncientCard` / `SetupForPlayer` / `SetupForTests`: only feed the description;
  `AfterObtained` recomputes both cards. `SetupForPlayer`'s bool result (the Orobas offer condition) is "the deck
  has a card in `TRANSCENDENCE_UPGRADES`".
- `BingBong._cardsToSkip`: dead state (see below).
- `DreamCatcher.ModifyExtraRestSiteHealText`, `Ectoplasm.AfterModifyingGoldGained`, `Fiddle.AfterPreventingDraw`,
  `FakeHappyFlower.AfterCombatEnd`, `IsActivating`/`DoActivateVisuals` (`FakeHappyFlower`, `IronClub`).
- `FakeSneckoEye.SetTestEnergyCostOverride` (TestMode only).
- `HeftyTablet` / `LeadPaperweight` / `MassiveScroll`: `CardChoiceHistoryEntry` run-history writes.
- `LoomingFruit.IconBaseName` / `HasCornucopia`.
- `FurCoat`: `MapPoint.AddQuest(this)` (map UI; see core request 9).
- `CallingBell.GenerateRewards`, `LargeCapsule.GetStrike/DefendForCharacter`: `TestMode.IsOff` branches.

## Things in the C# that look like bugs or are odd (ported as written)

- `BingBong`: the copy is added with `clonedBy: this`, so the nested `AfterCardChangedPiles` call stops at
  `clonedBy == null` and never reaches `CardsToSkip.Remove(card)`; the set is filled but never consulted.
- `FakeStrikeDummy`: `dealer != Owner.Creature && cardSource.Owner != Owner` can only be true for another player's
  card, so with one player a Strike played by anyone (e.g. an enemy-dealt hit with the player's card as source)
  gets the bonus. The guard is dropped as always-false.
- `FakeOrichalcum.BeforeSideTurnEnd` has no participants check (it relies on `_shouldTrigger`).
- `MusicBox._cardBeingPlayed` is not cleared at combat end (only `_wasUsedThisTurn` is).
- `FresnelLens`: a reward card it enchanted is enchanted again by `TryModifyCardBeingAddedToDeck` when picked if
  `Nimble.CanEnchant` allows stacking; ported literally (`CardCmd::can_enchant` decides).
- `Claws` passes `Owner.PlayerRng.Transformations` to `CardCmd.Transform`, but every transformation has a fixed
  replacement, so the stream is never drawn from (the gate notes "1 use in C#, 0 in Rust" for this reason).
- `MassiveScroll` is multiplayer-only (`IsAllowed => Players.Count > 1`); `AfterObtained` is ported literally and
  would fail in single player exactly as the C# would (no multiplayer-only card survives `CreateForReward`).

## Unsure

- `enchant_with_clone_of` (`ArchaicTooth`, `Claws`): the engine creates the enchantment fresh and I then copy the
  original's `state` / `disabled` onto it; C# clones first and then runs `ModifyCard` on the clone. Identical unless
  an enchantment's `on_enchant` depends on its own instance fields.
- `MawBank`: `Owner.RunState.BaseRoom == room` is ported as `cx.run().room_type == room.room_type` (true for the
  map point's room, false for a combat started inside an event). A sandbox combat counts as the base room.
- `BoomingConch`: `RunState.CurrentRoom.RoomType` is read from the combat (`combat::room_info`).
- `LeafyPoultice`: both replacements are rolled (in order, `PlayerRng.Transformations`) before
  `CardCmd::transform_many` removes the originals; C# interleaves roll and removal, but the options depend only on
  the original card.
- `Kaleidoscope`: `UnlockState.CharacterCardPools...StableShuffle(Niche)` is ported as the five character pools in
  `ModelId` order (Defect, Ironclad, Necrobinder, Regent, Silent) minus the owner's, then `Rng.shuffle`.
  `IsAllowedAtNeow` is `true` (all characters unlocked).
- `FurCoat`: `new Rng(Owner, Id)` is `Rng::new(seed + hash("FUR_COAT"))` (player slot 0). The
  `!p.Quests.Any(q => q is FurCoat)` filter is dropped (it cannot exclude anything with one Fur Coat).
- `HandDrill`: `dealer?.PetOwner == Owner` is "the dealer is one of the player's pets" (`combat().pets`).
- `DustyTome` (blocked): while no event presets `ANCIENT_CARD`, the `SetupForPlayer` draw happens at pickup.
- Tests for `FresnelLens`, `Glitter`, `BeautifulBracelet`, `ElectricShrymp` only assert that the enchantment is
  attached (the enchantment classes are stubs in another package).
