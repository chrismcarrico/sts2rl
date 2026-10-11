# Core requests: events-a

Two files are blocked (`ByrdonisNest`, `LuminousChoir`); each carries `// BLOCKED(core): <id>` at the
missing spot. In both the missing member is an `IsAllowed` query; a literal copy lives in
`crates/sts2-content-events/src/helpers_events_a.rs`, so both events behave as in the C# today and are
tested. Items 3-5 block nothing.

## 1. `player-has-event-pet` — blocks `ByrdonisNest`

C# members: `Player.HasEventPet()` and the model property `RelicModel.AddsPet`
(`true` for `Byrdpip` and `PaelsLegion`, `false` otherwise):

```csharp
public bool HasEventPet()
{
    if (!Relics.Any((RelicModel r) => r.AddsPet))
        return Deck.Cards.Any((CardModel c) => c is ByrdonisEgg);
    return true;
}
```

`ByrdonisNest.IsAllowed` is `runState.Players.All(p => !p.HasEventPet())`. `RelicDef` has no `adds_pet`
column and there is no `has_event_pet`. Other users in the C#: grep `HasEventPet` / `AddsPet`
(events in `events-b` and the pet relics are likely to need the same).

Wanted:

```rust
// sts2_core::types::RelicDef (generated table)
pub adds_pet: bool,
// sts2_core::shared (or query.rs)
/// `Player.HasEventPet()`
pub fn has_event_pet(g: &Game) -> bool;
```

Current behaviour: `helpers_events_a::has_event_pet` with the two relic ids hard-coded.

## 2. `relic-grab-bag-has-available-relics` — blocks `LuminousChoir`

C# member: `RelicGrabBag.HasAvailableRelics(IRunState runState)`:

```csharp
foreach (RelicRarity rarity in _rarities)
{
    List<RelicModel> availableDeque = GetAvailableDeque(rarity, runState, (RelicModel _) => true);
    if (availableDeque != null) return true;
}
return _mpFallbackDequeue.Any((RelicModel r) => r.IsAllowed(runState));
```

`LuminousChoir.IsAllowed` is `p.Gold >= 149 && p.RelicGrabBag.HasAvailableRelics(runState)`.
`run::relic_bag::available_rarity` (the port of `GetAvailableDeque`) is private and takes `&mut Game`
(it removes disallowed relics and may refresh a rarity), while `EventBehavior::is_allowed` only has `&Game`.

Wanted (either form):

```rust
// sts2_core::run::relic_bag
/// `RelicGrabBag.HasAvailableRelics(runState)` without the side effects (every pull repeats them).
pub fn has_available_relics(g: &Game, which: Bag) -> bool;
```

Current behaviour: `helpers_events_a::has_available_relics`, a read-only re-statement of
`GetAvailableDeque` over the public `RelicGrabBag` fields for the player's bag. It skips the C# side
effects (dropping disallowed relics from the deques, refreshing an empty rarity when `refresh_allowed`):
both are repeated by every pull, and the player's bag has `refresh_allowed == false`, so nothing
observable differs. Several `events-b` / relic classes call the same member.

## 3. `stable-shuffle-cards-with-rng` — non-blocking (`DoorsOfLightAndDark`, `BattlewornDummy`)

C#: `deck.Where(c => c.IsUpgradable).ToList().StableShuffle(Rng).Take(n)` with the **event's** `Rng`.
`CardPileCmd::stable_shuffle_cards(g, list, stream: Stream)` only takes a run stream.

Wanted:

```rust
// sts2_core::cmd::card_pile
pub fn stable_shuffle_cards_with(g: &mut Game, list: &mut [CardUid], rng: RngSel);
```

Current behaviour: `helpers_events_a::stable_shuffle_cards_event` (same comparator as the core
function, then `event::with_rng(cx, |r| r.shuffle(list))`), built from public pieces only.

## 4. `card-transform-to-random` — non-blocking (`AromaOfChaos`)

C#: `CardCmd.TransformToRandom(card, rng, style)`. Written out in the event as
`run::with_rng(g, RngSel::Event, |g, r| CardFactory::create_random_card_for_transform(g, c, false, r))`
followed by `CardCmd::transform`. A one-call form would save every user from repeating the
`IsInCombat = original.CombatState != null` decision:

```rust
// sts2_core::cmd::card
pub fn transform_to_random(cx: &mut Cx, original: CardUid, rng: RngSel) -> R<Option<AddResult>>;
```

## 5. `event-page-after-player-death` — non-blocking (`AbyssalBaths`, `ColossalFlower`, `DollRoom`)

An option handler that damages the player and then shows another page (`SetEventState`) has to stop
by hand when the damage was lethal: `event::choose_option` raises the next choice even though
`cx.g.lost` is set. Those three events check `cx.is_dead(CreatureId::PLAYER)` and return before the
next `choose_option`. It would be safer if the framework did this itself, e.g. `choose_option`
returning through a dedicated interrupt (or `visit`/`choose_option` documenting the required guard).
