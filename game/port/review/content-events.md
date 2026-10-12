# Content review: events (`events-a`, `events-b`, `events-ancient`)

Reviewed 66 event files (20 + 32 + 14) plus the three helper files
(`helpers_events_a.rs`, `helpers_events_b.rs`, `helpers_events_ancient.rs`), each statement by
statement against the C# header, and against the C# base classes / commands where the port
depends on them (`EventModel`, `AncientEventModel`, `EventRoom`, `CombatRoom`, `CombatState`,
`CrystalSphereMinigame` and its items, `MerchantEntry` / `MerchantRelicEntry`, `RelicGrabBag`,
`CardSelectCmd.FromDeckForEnchantment`, `ListExtensions.StableShuffle`, `TakeRandom`,
`UnlockState.Characters`, `DustyTome` / `TouchOfOrobas` / `ArchaicTooth.SetupForPlayer`,
`FoulPotion`, `OneOffSynchronizer.OfferCrystalSphereRewards`).

No test was run; every statement below comes from reading the code.

## Findings

### 1. HIGH (CERTAIN) - Combat-layout events: the enemies' `Rng.Niche` HP draws happen at room entry in C#, only at fight start in Rust

- Files: `crates/sts2-content-events/src/punch_off.rs` (C# lines 9-10 of the header:
  `LayoutType => EventLayoutType.Combat`, `CanonicalEncounter`; Rust lines 114-116, 131-148),
  `crates/sts2-content-events/src/the_lantern_key.rs` (C# header lines 8-9; Rust lines 47, 55-74),
  and `the_architect.rs` (same mechanism, no consequence because the run ends there).
- C#: `EventRoom.EnterInternal` does, right after `BeginEvent` and before `Hook.AfterRoomEntered`:
  `if (localEvent.LayoutType == EventLayoutType.Combat) localEvent.GenerateInternalCombatState(runState)`.
  `EventModel.GenerateInternalCombatState` generates the encounter's monsters and calls
  `CombatState.CreateCreature(monster, CombatSide.Enemy, slot)` for each, which calls
  `creature.SetUniqueMonsterHpValue(creaturesOnSide, RunState.Rng.Niche)` - one draw on the run's
  `Niche` stream per enemy (`NextItem` on the candidate set, or `NextInt` when it is empty; either
  way one draw). When the player later picks the fight, `EnterCombatWithoutExitingEvent` reuses
  `_combatStateForCombatLayout` with `ShouldCreateCombat = false`, and `CombatRoom.StartCombat`
  skips `CreateCreature`, so nothing is drawn again.
- Rust: `event::visit` does nothing for these events at entry. The creatures are created (and
  `Stream::Niche` drawn, `combat.rs` `unique_monster_hp`) only inside `event::enter_combat` ->
  `start_room_combat`, i.e. only if the fight option is taken.
- Situation: the player enters `PunchOff` and picks **Nab** (curse + relic, no fight), or enters
  `TheLanternKey` and picks **Return the key** (100 gold, no fight). C# has consumed 2 (`PunchOff`:
  two `PunchConstruct`) or 1 (`TheLanternKey`: `MysteriousKnight`) `Niche` draws; Rust has
  consumed none. From then on every `Niche` consumer is out of step for the rest of the run -
  first of all the HP roll of every monster in every later combat.
- When the fight is taken the number of draws is the same on both sides; they are only made
  earlier in C# (before the room-entered hooks instead of at fight start). I found no concrete
  situation where that ordering alone changes a result.
- `port/notes/events-b.md` ("Dropped (presentation)", last-but-one bullet) argues the two are
  equivalent because the encounter's own Rng is seeded from seed + floor + id. That is true for
  `GenerateMonsters` (the `PunchConstruct` HP reductions), but it overlooks the `Niche` draw in
  `CreateCreature`.
- The event files cannot fix this alone: the draw belongs where `EventRoom.EnterInternal` calls
  `GenerateInternalCombatState` (engine `event::visit`), with the fight then reusing those
  creatures.

### 2. LOW (CERTAIN) - `WelcomeToWongos`: badge branch unreachable because profile progress is fixed at 0

- File: `crates/sts2-content-events/src/welcome_to_wongos.rs`, C# `CheckObtainWongoBadge`
  (header lines 84-104), Rust `progress_wongo_points` (lines 150-154) and
  `check_obtain_wongo_badge` (lines 162-178).
- C#: `SaveManager.Instance.Progress.WongoPoints % 2000 + pointsEarned >= 2000` grants
  `WongoCustomerAppreciationBadge` on a purchase. Rust takes the saved points as 0, so the relic
  is never obtained (max 32 points per visit).
- Differs only for a profile that already holds >= 1968 (mod 2000) Wongo points from earlier
  runs. Documented by the porter (notes, core request 5); listed here because it is the one
  place in these packages where a relic grant depends on state the simulator does not have.

No other behavioural difference was found.

## Files reviewed with no finding

### events-a (20)

`abyssal_baths`, `amalgamator`, `aroma_of_chaos`, `battleworn_dummy`, `brain_leech`, `bugslayer`,
`byrdonis_nest`, `colorful_philosophers`, `colossal_flower`, `dense_vegetation`, `doll_room`,
`doors_of_light_and_dark`, `drowning_beacon`, `field_of_man_sized_holes`,
`grave_of_the_forgotten`, `hungry_for_mushrooms`, `infested_automaton`, `jungle_maze_adventure`,
`lost_wisp`, `luminous_choir`; `helpers_events_a.rs`.

Checked in particular: every `IsAllowed` threshold (canonical 149 for `LuminousChoir`, HP >= 19,
act index tests, `HasEventPet`, `HasAvailableRelics` - the C# refresh has no RNG and the player
bag is created with `refreshAllowed: false`); `CalculateVars` draws (`NextInt(61,100)`,
`NextFloat(-15,15)` x2 with `(decimal)float`, `NextInt(-15,16)`, `NextInt(0,50)`);
`ColorfulPhilosophers` pool order and the single `NextInt(4)`; `DollRoom` `NextItem` vs
`StableShuffle` (sort by model id, then shuffle) and `Take(2)`; `StableShuffle` of deck cards by
`CardModel.CompareTo` (id, then upgrade level) with the event Rng for `DoorsOfLightAndDark` and
`BattlewornDummy.Resume`; `BattlewornDummy` encounter slots (`SETTING` 0, `RAN_OUT_OF_TIME` 1,
matching the encounter and `BattlewornDummyTimeLimitPower`), `Rewards`-stream potion pick;
damage `ValueProp`s and amounts; removal / enchant / transform selection bounds and filters.

### events-b (32)

`morphic_grove`, `potion_courier`, `ranwid_the_elder`, `reflections`, `relic_trader`,
`room_full_of_cheese`, `round_tea_party`, `sapphire_seed`, `self_help_book`, `slippery_bridge`,
`spiraling_whirlpool`, `spirit_grafter`, `stone_of_all_time`, `sunken_statue`, `sunken_treasury`,
`symbiote`, `tablet_of_truth`, `tea_master`, `the_future_of_potions`, `the_legends_were_true`,
`this_or_that`, `trash_heap`, `unrest_site`, `war_historian_repy`, `waterlogged_scriptorium`,
`wellspring`, `whispering_hollow`, `wood_carvings`, `zen_weaver`; `helpers_events_b.rs`.
(`punch_off`, `the_lantern_key`: finding 1; `welcome_to_wongos`: finding 2. Their option
handlers themselves match the C#.)

Checked in particular: `is_tradable` against `RelicModel.IsTradable` (rarity values 1, 6, 7 =
Starter, Event, Ancient; `SpawnsPets` = Byrdpip, BoundPhylactery, PhylacteryUnbound);
`RelicTrader` laziness (`OwnedRelics` shuffle in `CalculateVars`, three bag pulls only when a
relic is tradable); `RanwidTheElder` / `StoneOfAllTime` draw order and the no-draw on an empty
list, the two unused `NextInt(100)`; `TheFutureOfPotions` one type roll per belt potion (all of
them, in slot order) at option generation; `SlipperyBridge.GetNewRandomCard` candidate rules;
`TabletOfTruth` cost table, pre-increment `_decipherCount == 4` test and the kill branch;
`Reflections` list rebuilding; `CanRemovePotions` set / restored on every path; gold-then-damage
vs damage-then-gold orders; `DynamicVar.IntValue` truncation points (`SpiralingWhirlpool` heal).

### events-ancient (14)

`neow`, `darv`, `nonupeipe`, `orobas`, `pael`, `tanx`, `tezcatara`, `vakuu`, `the_architect`,
`tinker_time`, `trial`, `endless_conveyor`, `fake_merchant`, `crystal_sphere`;
`helpers_events_ancient.rs`.

Checked in particular:
- Ancients: pool contents and order, conditional entries (Swift >= 4, Instinct >= 3, Goopy >= 3,
  removable >= 5, Basic Strike, no event pet, act index 1 / 2), `Pael`'s `AddRange(list)`
  doubling, the exact draw sequence of each (`NextItem` per passing set incl. one-element sets,
  `UnstableShuffle`, `NextBool`, `NextFloat() < 0.3333333f`), `Neow`'s skipped `NextBool` after
  Large Capsule and the paired exclusions; `DustyTome.SetupForPlayer` (`PlayerRng.Rewards`, at
  option generation, only on the `NextBool` true branch); relic slot layouts against
  `dusty_tome.rs`, `sea_glass.rs`, `touch_of_orobas.rs` (all id + 1 in the slots the event
  writes); `UnlockState.Characters` order (Ironclad, Silent, Regent, Necrobinder, Defect).
- `CrystalSphere`: corner clearing, item list and sizes, `CanPlaceHere` / `PlaceItem` (one
  `NextItem` per placed item, none after the first failure), retry loop with accumulated items
  and repeated `Revealed` subscriptions, big-tool clearing order, curse on reveal, reward
  construction order with the potion `NextItem` at `ToReward` time, gold 10 / 30, only fogged
  cells clickable (`NCrystalSphereCell` mouse filter), tool switch free of charge, cost
  `50 + NextInt(1,50)`, 3 vs 6 divinations.
- `FakeMerchant`: shuffle of nine with the event Rng, six entries, each priced with
  `Math.Round((float)50 * Shops.NextFloat(0.85f, 1.15f))` (banker's rounding on the double),
  no `ModifyMerchantPrice` / restock outside a `MerchantRoom`, `AfterItemPurchased` with the
  gold spent, Foul Potion fight rewards (rug, then stocked relics in inventory order), no resume.
- `TinkerTime`: `TakeRandom(2)` = shuffle of all three then take two, twice; `MadScience` slots
  0 / 1 and rider discriminants match `mad_science.rs`.
- `Trial`: `NextInt(3)` on Accept (also after Reject), all six verdict handlers.
- `EndlessConveyor`: `RollDish` in `CalculateVars` and after each grab, every fifth roll fixed
  with no draw, weights, last-dish exclusion, Golden Fysh only after the first roll and free of
  charge, lock below 40 gold.

## Verdicts on the porters' unsure items

### events-a

- Death inside an event (`AbyssalBaths`, `ColossalFlower`, `DollRoom`): correct. The draws
  before the next page are kept; nothing observable differs once the player is dead.
- `DollRoom` option keys / `.with_relic`: presentation only. Correct.
- `LuminousChoir.IsAllowed` uses the canonical 149: correct, `CalculateVars` only runs in
  `BeginEvent` on the mutable copy (its only caller).
- `GraveOfTheForgotten` (Decay added before the selection): correct.
- `BattlewornDummy` slots and `SetEventFinished` before the reward: correct.
- `ColorfulPhilosophers` (all characters unlocked, one `NextInt(4)`): correct under the
  everything-unlocked assumption the engine makes everywhere.
- `JungleMazeAdventure` (`Dec::from_f32`, truncating `GainGold`, kept 3-element shuffle):
  correct; `Dec::from_f32` implements the 7-significant-digit `(decimal)float` conversion.
- `InfestedAutomaton`, `HungryForMushrooms`, `AbyssalBaths` notes: correct.
- "Blocked" `ByrdonisNest` / `LuminousChoir`: both conditions are live and match the C#.

### events-b

- `LayoutType` / `CanonicalEncounter` of `PunchOff` and `TheLanternKey` "so the result is the
  same": **wrong**, see finding 1.
- `CanRemovePotions` restored before `event::finish` in each handler: correct, every finishing
  path restores it, and rewards offered before the finish still see it false as in the C#.
- Death inside an event (`SlipperyBridge`, `TabletOfTruth`): correct.
- `RelicTrader`, `RanwidTheElder`, `TheFutureOfPotions`, `StoneOfAllTime`, `TabletOfTruth`,
  `SlipperyBridge`, `WarHistorianRepy`, `PunchOff` (unused Gold roll kept), `RoomFullOfCheese`,
  `WoodCarvings`, `ZenWeaver`, `UnrestSite` / `SpiralingWhirlpool`: all as the C#.
- `TheFutureOfPotions` "blocked on `AfterGenerated`": stale. The file uses
  `Reward::upgrading_after_generated()`, which the engine applies on generation.
- `WelcomeToWongos` profile progress = 0: finding 2 (accepted simplification).
- `WarHistorianRepy` dropped `FreedRepy` / `CompleteQuest`: correct, read only by a background
  VFX and by map-point history.

### events-ancient (ancients)

- `Vakuu.Visits` = 1, `Darv` modifier filter always true, `Orobas` all characters unlocked:
  correct under the simulator's assumptions; none changes a draw.
- `ArchaicTooth.SetupForPlayer` orphan card not created: correct, it draws no RNG
  (`GetTranscendenceTransformedCard` only creates / upgrades / enchants).
- `Orobas` locked third option with a draw on the one-element list: correct.
- `Pael` doubling, `Tezcatara` soup condition: correct.
- "`run::has_event_pet` ignores `ByrdonisEgg`": stale. The engine function now checks the egg;
  the helper's doc comment in `helpers_events_ancient.rs` still says otherwise.
- `ReplaceNullOptions` not modelled: correct that nothing depends on it.

### events-bespoke

- `TheArchitect`: only the number of dialogue clicks depends on the missing profile; the
  dropped `Rng.Shuffle` / `DivideWildly` draws are on the event's own Rng, which nothing reads
  afterwards. No gameplay difference. (Its creature is also created at room entry in C#, one
  `Niche` draw, see finding 1; irrelevant at the end of the run.)
- `TinkerTime` preview cards not created: correct, no RNG.
- `Trial.DoubleDown` as `lost = true`: reasonable; abandoning and dying both end the run as a
  loss. `EntrantNumber` uses `Rng.Chaotic`: correctly dropped.
- `EndlessConveyor` kept oddities (locked free Golden Fysh, float edge): as the C#.
- `FakeMerchant` "blocked on `fake-merchant-foul-potion-thrown`": stale, the engine forwards
  the potion through `event::foul_potion_thrown`. Local `try_purchase` instead of
  `shop::purchase`: correct, the price hook and restock only apply in a `MerchantRoom`.
- `CrystalSphere` repeated subscriptions after a failed `PopulateItems`: ported literally and
  correct; potion `expect` on an empty rarity list matches the C# exception.
- "Potions cannot be used while a room choice is pending": stale, `Cx::choose` now replays belt
  actions taken while a screen is open.

## Not reviewed

Nothing in the three packages was skipped. Engine functions the events call
(`relic_bag::pull_next_relic_from_front*`, `rewards::offer_custom`, `rewards::create_for_reward`,
`CardSelectCmd::*`, `CardCmd::transform*`, reward population with an Rng override) were read
only as far as needed to confirm how the events use them, not audited in full.
