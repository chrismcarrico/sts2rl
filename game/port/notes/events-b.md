# Notes: events-b

32 files: **31 done, 1 blocked** (`TheFutureOfPotions`), 0 stubs. 101 tests in
`crates/sts2/tests/pkg_events_b.rs` (every option of every event, every locked option, every conditional
`IsAllowed`); `Wellspring` was already done and is tested in `events_basic.rs`.
Core requests in `port/core_requests/events-b.md`.

## Blocked

- `TheFutureOfPotions`: `CardReward.AfterGenerated` (`card-reward-after-generated`). The event populates
  its card reward itself, upgrades the three cards and then offers it, which reproduces the first
  generation exactly; only a reroll of that reward (Driftwood) loses the upgrades. Tested.

## Helpers (`crates/sts2-content-events/src/helpers_events_b.rs`)

- `hp_loss`: `CreatureCmd.Damage(ctx, Owner.Creature, x, Unblockable | Unpowered, null, null)`.
- `transform_to_random` (event Rng) / `transform_to`: `CardCmd.TransformToRandom`, `CardCmd.TransformTo<T>`.
- `potions`: `Owner.Potions` (non-empty slots in slot order) with the slot index `PotionCmd::discard` wants.
- `is_tradable` / `valid_relics`: `RelicModel.IsTradable`, with `SpawnsPets` hard-coded (request 3).
- `character_and_shared_potions`: character potion pool followed by the shared pool.

## Instance fields

`run` replays from the start of the event whenever a choice is answered, so fields that are only used
inside one visit are locals of `run`: `SlipperyBridge` (`_numberOfHoldOns`, `_randomCardToLose`,
`_skippedRemovals`), `TabletOfTruth` (`_decipherCount`), `StoneOfAllTime` (`_drinkAndLiftPotion`),
`WelcomeToWongos` (`_featuredItem`), `TheFutureOfPotions` (`_cardTypes`). `RelicTrader` keeps
`_ownedRelics` / `_newRelics` in `event::state` because `CalculateVars` creates them before `run`.

## Dropped (presentation)

- All `StringVar`s (card / relic / potion / enchantment titles and descriptions), hover tips,
  `ThatDoesDamage`, `ThatDecreasesMaxHp`, `ThatWillKillPlayerIf`, `ThatHasDynamicTitle`,
  `ThatWontSaveToChoiceHistory`, VFX/SFX, screen shake, waits, `CardCmd.Preview*`, `NCardEnchantVfx`.
- `PunchOff`: `_punchCts`, `AfterEventStarted`, `PunchEachOther`, `OnRoomExited` (the punching animation loop).
- `Reflections.OnRoomEnter`, `SlipperyBridge.OnRoomEnter` (mirror / rain VFX).
- `TheFutureOfPotions.GameInfoOptions`, `ChoiceTitle`, `ChoiceDescription`; `RanwidTheElder`'s option titles.
- `WarHistorianRepy`: `ExtraFields.FreedRepy` (read only by `NQueenRepyBgVfx`) and `PlayerCmd.CompleteQuest`
  (map-point history for the run summary).
- `WelcomeToWongos`: `Owner.ExtraFields.WongoPoints` (profile progress, request 5).
- `SunkenTreasury.SecondChest`: the `Monologue` text variable.
- `LayoutType` / `CanonicalEncounter` of `PunchOff` and `TheLanternKey`: the encounter shown behind the
  event. Its monsters are generated when the fight starts instead of when the room is entered; the
  encounter Rng is seeded from run seed + total floor + id, so the result is the same.
- `IsShared`: only changes the Rng seed slot in multiplayer.

## Decisions and unsure spots

- **`CanRemovePotions`** (`RanwidTheElder`, `StoneOfAllTime`, `TheFutureOfPotions`): `BeforeEventStarted`
  is `before_event_started`; `OnEventFinished` has no hook, so each handler restores the flag right
  before `event::finish` (request 2).
- **Death inside an event.** `SlipperyBridge.HoldOn` and `TabletOfTruth.Decipher` damage / kill the player
  and then call `SetEventState`; the Rust returns before the next page once the player is dead. The
  draws that precede that page are still taken (`GetNewRandomCard` after a lethal hold-on). Events
  whose damaging handler ends in `SetEventFinished` run to the end as in the C# (the relic of
  `RoomFullOfCheese.Search` / `TrashHeap.DiveIn` / `RoundTeaParty.ContinueFight` is still obtained;
  `rewards::offer_custom` itself does nothing for a dead player).
- **`RelicTrader`**: `CalculateVars` is where `OwnedRelics` (one `StableShuffle` with the event Rng) and,
  only if at least one relic is tradable, `NewRelics` (three pulls from the grab bag) are first read.
  All three new relics leave the bag even though one is obtained. `StableShuffle` sorts by model id
  (`AbstractModel.CompareTo`) before shuffling. With no tradable relic the only option is `PROCEED`.
- **`RanwidTheElder`**: the event Rng is drawn for the potion first, then for the relic
  (`NextItem` of an empty list draws nothing). The gold option is never locked: `LoseGold` clamps at 0.
  The relic option carries the relic through `.with_relic`; the potion option cannot name its potion
  (there is no `EventOption` field for it).
- **`TheFutureOfPotions`**: the first option built reads `PotionToCardType[potion]`, which rolls a card
  type for **every** potion in the belt (also a fourth one that gets no option), in slot order.
  Without potions (only reachable with `debug_enter_event`) the C# sets a page without options, which
  marks the event finished; the Rust finishes it the same way. The reward filter is
  `CardFilter::TypeAndRarity`.
- **`StoneOfAllTime`**: `Rng.NextInt(100)` after Lift / Push is an unused draw, kept. With no potion
  and no card that can take Vigorous both options are locked (`choose_option` asserts); `IsAllowed`
  requires a potion, so this needs `debug_enter_event` and an attack-less deck.
- **`TabletOfTruth`**: `_decipherCount == 4` in `LoseMaxHpAndUpgrade` is the count *before* the fifth
  decipher's increment; `GetDecipherCost()` for count 4 is `MaxHp - 1` at that moment. When the cost is
  not below max HP the player loses `MaxHp - 1` max HP and is killed (`CreatureCmd::kill(.., false)`).
- **`SlipperyBridge`**: `_skippedRemovals` is a `HashSet<CardModel>` only used for `Add` / `Contains`; a
  `Vec` with a membership check. `RandomCardToLose.Title` would throw on an empty deck in the C#; the
  Rust asserts. The initial candidates exclude Basic cards, later ones only exclude the previous card's
  class and everything skipped so far.
- **`WelcomeToWongos`**: profile progress is taken as 0 (request 5), so the badge branch and the
  `AFTER_BUY_BADGE_COUNTER` page are unreachable; the code is there. The featured relic is pulled (and
  lost from the bag) when the options are generated, bought or not.
- **`WarHistorianRepy`**: `IsAllowed` is `false` (the event is only entered by other content). The
  second-unlock handlers call `SetEventFinished` *before* removing keys and granting the reward, as in
  the C#. Multiplayer branches (`Players.Count > 1`) are dropped.
- **`PunchOff`**: `Gold` is rolled in `CalculateVars` (`Rng.NextInt(91, 99)`) and never used by an option.
- **`RoomFullOfCheese.Gorge`**: the prompt is the event's own loc string (`Prefs::source(2)`); the eight
  cards do roll for upgrades (no `NoUpgradeRoll`), as in the C#.
- **`WoodCarvings`**: Bird / Torus use `FromDeckGeneric` with the transform prompt, so the choice is a
  `SelectKind::DeckGeneric` (quest cards are not excluded as they are by `FromDeckForTransformation`;
  the filter requires Basic rarity anyway).
- **`ZenWeaver`**: Breathing Techniques is never locked (`LoseGold` clamps); the two removal options pay
  *after* the removal. `IsAllowed` reads the canonical `EmotionalAwarenessCost` (125).
- **`UnrestSite`** / **`SpiralingWhirlpool`**: `decimal` comparisons and products (`MaxHp * 0.70m`,
  `MaxHp * 0.33m`); the heal truncates (`Heal.IntValue`).

## C# oddities kept

- `SunkenStatue.DiveIntoWater` and `ThisOrThat.Plain` order: gold then damage / damage then gold, as written.
- `SpiritGrafter.Rejection` upgrades before it damages.
- `Reflections.TouchAMirror` builds the upgradable list after the downgrades, so a card that was just
  downgraded can be upgraded again.
- `TrashHeap`'s relic is not removed from the grab bags by the event itself (`RelicCmd.Obtain` does it).
