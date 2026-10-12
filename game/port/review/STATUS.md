# Review findings tracker

| Source | Finding | Severity | Status |
|---|---|---|---|
| core-cards | `ModifyShuffleOrder` ran after draw-pile cards were detached (Perfect Fit on mid-combat shuffles) | MEDIUM | fixed, test `run_layer::perfect_fit_*` |
| core-cards | card var cap 999,999,999 missing | LOW | fixed |
| core-cards | transform scope for a deck card during combat | LOW | open (no content reaches it) |
| core-cards | deck-add prevention callbacks not interleaved per card | LOW | open (no model overrides `ShouldAddToDeck`) |
| core-commands | potions usable while `CanRemovePotions` is false | MEDIUM | fixed, test `run_layer::locked_belt_*` |
| core-commands | `DamageReceived` / `PowerReceived` history actor | LOW | fixed |
| core-commands | `Damage` uses global combat instead of first target's | LOW | open |
| core-commands | orb passive no-ops once the orb left the queue | LOW | open |
| core-combat | `ready_to_end_turn` cleared/consumed at the wrong points | LOW | fixed |
| core-combat | gold proportion divided by creatures, not monster classes | LOW | fixed |
| core-combat | `AfterSideTurnStart` participants recomputed | LOW | open |
| core-combat | enemy list not re-sorted for slot names outside `Encounter.Slots` | LOW | open |
| core-combat | `CreatureId` was 8 bits | LOW | fixed (16 bits) |
| core-dispatch | choices raised inside `AfterDeath` / `AfterDiedToDoom` / `BeforeSideTurnStart` resolve inline; C# defers them | MEDIUM | open (needs the action-queue ordering traced; known limit) |
| core-dispatch | later listeners run before an earlier listener's pending choice in `BeforeFlush`/`BeforeTurnEnd`/`AfterTurnEnd` | LOW | open |
| core-dispatch | RC scope keyed on combat existence, not the card's combat state | LOW | open |
| core-dispatch | arena slot reuse can revive a stale card listener within one dispatch | LOW | open |
