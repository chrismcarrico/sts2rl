# Notes: events-a

20 files: **18 done, 2 blocked** (`ByrdonisNest`, `LuminousChoir`), 0 stubs. 56 tests in
`crates/sts2/tests/pkg_events_a.rs` (every option of every event, every conditional `IsAllowed`).
Core requests in `port/core_requests/events-a.md`.

## Blocked

- `ByrdonisNest`: `IsAllowed` needs `Player.HasEventPet()` / `RelicModel.AddsPet` (`player-has-event-pet`).
- `LuminousChoir`: `IsAllowed` needs `RelicGrabBag.HasAvailableRelics` (`relic-grab-bag-has-available-relics`).

Both conditions are live through literal copies in `helpers_events_a.rs` and are tested; the files are
marked blocked only because the member belongs in the engine.

## Helpers (`crates/sts2-content-events/src/helpers_events_a.rs`)

- `stable_shuffle_cards_event` / `upgrade_random_deck_cards`: `StableShuffle(Rng)` of deck cards with the
  event's Rng (`DoorsOfLightAndDark.Light`, `BattlewornDummy.Resume` setting 2).
- `zero_cost_not_x_filter`: `InfestedAutomaton.TouchCore`'s card filter, registered through
  `Registry::card_filter`; the index it gets is kept in a `OnceLock` (set once, in `register`).
- `has_event_pet`, `has_available_relics`: see Blocked.

## Dropped (presentation)

- All `StringVar`s (card / relic / potion / enchantment titles), hover tips, `ThatDoesDamage`,
  `ThatDecreasesMaxHp`, VFX/SFX, screen shake, `Task.Delay`, `CardCmd.PreviewCardPileAdd`, `NCardEnchantVfx`.
- `DollRoom`: `_ambienceHandle`, `BeforeEventStarted`, `OnEventFinished`, `StopAudio` (ambience audio only).
- `MAINTAIN_CONTROL`'s `AromaPrinciple` text variable (`AromaOfChaos`).
- `IsShared`: only changes the Rng seed slot in multiplayer.

## Decisions and unsure spots

- **Death inside an event.** `AbyssalBaths` (Immerse/Linger), `ColossalFlower` (ReachDeeper) and `DollRoom`
  (TakeSomeTime/Examine) deal damage and then call `SetEventState`. If the damage kills the player the Rust
  returns before the next `choose_option` (the run is lost; the C# shows the page under the game-over
  screen). RNG draws that precede the page are still taken. See core request 5.
- **`DollRoom` doll options.** The C# builds them with the relic's title as title and text key
  (`relic.Title.GetRawText()`) plus a hover tip, without setting `EventOption.Relic`. The Rust uses the key
  `DOLL_ROOM.pages.TAKE.options.TAKE` (the description's key) and attaches the relic with `.with_relic`
  so the choice is identifiable. Presentation only.
- **`LuminousChoir.IsAllowed`** reads `DynamicVars.Gold` of the *canonical* event, on which `CalculateVars`
  never ran: the threshold is the base 149, not the rolled price (100..=149). Ported that way, so the event
  can be allowed while the rolled price is lower than what the player has; never the other way round.
  The locked `OFFER_TRIBUTE_LOCKED` option therefore only appears if gold drops between the roll and the
  page (`AfterRoomEntered` hooks cannot do that today), or through `debug_enter_event`.
- **`GraveOfTheForgotten`** likewise: `IsAllowed` already requires an enchantable card, so `CONFRONT_LOCKED`
  is only reachable through `debug_enter_event`. `Confront` adds `Decay` *before* the selection; a curse can
  never take an enchantment, so the order does not change the candidates.
- **`BattlewornDummy`**: the encounter's `Setting` / `RanOutOfTime` are state slots 0 / 1 of
  `BattlewornDummyEventEncounter` (constants `SETTING`, `RAN_OUT_OF_TIME` in the monsters crate, repeated
  here because content crates do not depend on each other). The `SettingNHp` vars are set both in
  `calculate_vars` (CanonicalVars) and at the top of `run` (GenerateInitialOptions), as in the C#;
  `Creature.ScaleHpForMultiplayer` is the identity for one player. `Resume` calls `SetEventFinished`
  before granting the reward, as in the C#.
- **`ColorfulPhilosophers`**: every character is unlocked in this port, so `IsAllowed` is always true and
  four pools are candidates; exactly one `Rng.NextInt(4)` removes one. The three `CardCreationOptions` use
  the plain constructor (no `NoUpgradeRoll`), so the offered cards do roll for upgrades, as in the C#.
- **`JungleMazeAdventure`**: `(decimal)Rng.NextFloat(-15f, 15f)` is `Dec::from_f32`; the gold vars are
  fractional and `GainGold` truncates. The `_fx` `StableShuffle(Rng)` only orders VFX but draws from the
  event Rng, so a 3-element shuffle is kept.
- **`InfestedAutomaton.TouchCore`**: the filter reads `EnergyCost.Canonical == 0 && !CostsX` from the card
  table (`CardDef::cost`, `cost_x`).
- **`HungryForMushrooms`**: `ThatDoesDamage(15m)` on the Fragrant Mushroom option is display only; the
  damage is the relic's own pickup effect (relic package).
- **`AbyssalBaths`**: `CreatureCmd.Damage(ctx, creature, DynamicVars.Damage, null, null)` passes a
  `DamageVar`; ported as its value with `Unblockable | Unpowered`. `LingerCount` only selects the page key.

## C# oddities kept

- `ColossalFlower`: `Prize1..3` vars exist only for text; gold comes from `_prizeCosts[NumberOfDigs]`.
- `FieldOfManSizedHoles`: the `Gold` var (75) is declared and never used.
- `BrainLeech`: `CardChoiceCount` is declared and never used.
