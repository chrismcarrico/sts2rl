# Core requests: events-ancient (ancients)

Nothing here blocks an ancient: both members are ported literally in
`crates/sts2-content-events/src/helpers_events_ancient.rs` and tested.

## 1. `player-has-event-pet-egg` — engine function disagrees with the C#

C# member: `Player.HasEventPet()` (`MegaCrit.Sts2.Core.Entities.Players/Player.cs`):

```csharp
public bool HasEventPet()
{
    if (!Relics.Any((RelicModel r) => r.AddsPet))
        return Deck.Cards.Any((CardModel c) => c is ByrdonisEgg);
    return true;
}
```

`sts2_core::run::has_event_pet` only checks the relics (`Byrdpip`, `PaelsLegion`) and never the deck.
Needed by `Pael` (`if (!Owner.HasEventPet()) list2.Add(PaelsLegionOption)`); also `ByrdonisNest` and any
relic that calls it.

Wanted (same signature, fixed body):

```rust
/// `Player.HasEventPet()`
pub fn has_event_pet(g: &Game) -> bool {
    g.player.relics.iter().any(|r| matches!(r.id, RelicId::Byrdpip | RelicId::PaelsLegion))
        || g.player.deck.iter().any(|c| g.card(*c).id == CardId::ByrdonisEgg)
}
```

Until then `Pael` uses `helpers_events_ancient::has_event_pet`.

## 2. `unlock-state-characters`

C# member: `UnlockState.Characters` (`ModelDb.AllCharacters` minus characters whose epoch is not
revealed), used by `Orobas.GenerateInitialOptions`:
`Rng.NextItem(Owner.UnlockState.Characters.Where(c => c.Id != character.Id))`.

The order is `ModelDb.AllCharacters`: Ironclad, Silent, Regent, Necrobinder, Defect. `CharacterId::ALL`
is alphabetical and includes `Deprived` and `RandomCharacter`.

Wanted:

```rust
// sts2_core::run (or factory)
/// `Owner.UnlockState.Characters` (everything unlocked: `ModelDb.AllCharacters`, in its order).
pub fn unlocked_characters(g: &Game) -> Vec<CharacterId>;
```

Until then `Orobas` uses `helpers_events_ancient::UNLOCKED_CHARACTERS`.
