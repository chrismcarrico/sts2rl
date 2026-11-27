# Core requests from the events content pass (events-a, events-b, events-ancient)

## 1. Per-player rewards for an event's combat (`Reward` has no player)

C#: `new RelicReward(player)`, `new PotionReward(player)`, `new SpecialCardReward(card, player)` added
to the `extraRewards` of `EnterCombatWithoutExitingEvent`, one set per player
(`foreach (Player player in Owner.RunState.Players)`): PunchOff.Fight, TheLanternKey.Fight,
FakeMerchant.FoulPotionThrown.

Rust: `Reward` carries no player and `AfterCombat::Event { extra_rewards }` is offered to `P0`
(`run/mod.rs`, `MP-TODO(room)`). The events add only the owner's rewards (`// MP-APPROX:`).

Request: a player on each extra reward (or `extra_rewards: Vec<(PlayerId, Reward)>`), offered to that
player after the combat. The events then loop over `g.player_ids()`; for TheLanternKey each
player's key card is `run::create_card(g, p, CardId::LanternKey)`.

## 2. One event state per player (`EventSynchronizer.GetEventForPlayer`)

`run().event` holds a single `EventState` (with `.player`), and the room code visits events for
`P0` only (`run::event::visit(cx, PlayerId::P0, ..)`, `MP-TODO(room)`). The C# keeps one event
model per player (ancients and non-shared events run separately for each player; a shared event
is one event the party votes on, and its chosen handler runs on every player's copy with that
copy's `Owner`). FakeMerchant reads each player's copy (`GetEventForPlayer(player).Inventory`);
it is unreachable in multiplayer (`IsAllowed` is false when `Players.Count > 1`), so it is only
marked `// MP-APPROX:`.

Request: per-player event states (or a visit per player) when the room code becomes multiplayer.
The event content already uses `event::owner(g)` everywhere, so it needs no change for that.
