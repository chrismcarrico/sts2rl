# Core requests: events-b

One file is blocked (`TheFutureOfPotions`, request 1). Requests 2-6 block nothing: the events work
today through literal local copies in `crates/sts2-content-events/src/helpers_events_b.rs` or inline code.

## 1. `card-reward-after-generated` — blocks `TheFutureOfPotions`

C# member: `CardReward.AfterGenerated` (event), raised inside `CardReward.Populate()` right after
`CardFactory.CreateForReward` filled `_cards` (first generation *and* every reroll):

```csharp
IEnumerable<CardCreationResult> collection = CardFactory.CreateForReward(Player, OptionCount, cardCreationOptions);
_cards.Clear();
_cards.AddRange(collection);
IReadOnlyList<CardRewardAlternative> extraOptions = CardRewardAlternative.Generate(this);
AfterGenerated?.Invoke();
```

`TheFutureOfPotions.Trade` subscribes `UpgradeCardsInReward` (`CardCmd.Upgrade` on every card of the
reward). `run::types::CardReward` has no such callback and `CardCreationFlags` has no "upgrade all".

Wanted (the reward stays plain data):

```rust
// sts2_core::run::types::CardReward
/// `AfterGenerated += () => foreach (card in Cards) CardCmd.Upgrade(card)` (TheFutureOfPotions).
pub upgrade_after_generated: bool,
// sts2_core::run::types::Reward
pub fn upgrading_after_generated(self) -> Reward;   // builder; applied in populate_card_reward after create_for_reward
```

Current behaviour: the event builds the reward, calls `rewards::populate` itself, upgrades
`rewards::reward_cards(&reward)` and then hands the populated reward to `rewards::offer_custom`.
`rewards::generate` populates first and leaves a populated card reward alone, so the first generation
is identical (same draws, same order relative to the reward hooks). What is missing: a **reroll**
of that reward (Driftwood sets `can_reroll`) regenerates the cards through `populate_card_reward`
without upgrading them.

## 2. `event-on-finished` — non-blocking (`RanwidTheElder`, `StoneOfAllTime`, `TheFutureOfPotions`)

C# member: `EventModel.OnEventFinished()` (virtual), called once through `EnsureCleanup()` from
`SetEventFinished` and from `EventRoom.Exit`. The three events use it for `Owner.CanRemovePotions = true`
(set to `false` in `BeforeEventStarted`).

Wanted:

```rust
// sts2_core::registry::EventBehavior
/// `OnEventFinished()`: once, when the event finishes or its room is left.
fn on_event_finished(&self, cx: &mut Cx) -> R { Ok(()) }
```

Current behaviour: each handler sets `cx.player.can_remove_potions = true` just before `event::finish`.
Every path of the three events ends in `event::finish`, so nothing differs today.

## 3. `relic-is-tradable` — non-blocking (`RanwidTheElder`, `RelicTrader`)

C# members: `RelicModel.IsTradable` and the model property `RelicModel.SpawnsPets` (`true` for `Byrdpip`,
`BoundPhylactery`, `PhylacteryUnbound`):

```csharp
if (IsUsedUp) return false;
if (HasUponPickupEffect) return false;
if (IsMelted) return false;
if (SpawnsPets) return false;
return !(Rarity is Starter or Event or Ancient);
```

Wanted:

```rust
// sts2_core::types::RelicDef (generated table)
pub spawns_pets: bool,
// sts2_core::shared (or query.rs)
/// `RelicModel.IsTradable`
pub fn is_tradable(g: &Game, relic: RelicRef) -> bool;
```

Current behaviour: `helpers_events_b::is_tradable` (`relic_b(id).is_used_up`, `def().upon_pickup`,
`is_melted`, the three pet relics hard-coded, `def().rarity`).

## 4. `card-transform-to-random` / `card-transform-to` — non-blocking (`MorphicGrove`, `Symbiote`, `WhisperingHollow`, `WoodCarvings`)

Same as events-a request 4. `CardCmd.TransformToRandom(card, Rng, style)` with the event Rng and
`CardCmd.TransformTo<T>(card, style)` are written out in `helpers_events_b::{transform_to_random, transform_to}`.

```rust
// sts2_core::cmd::card
pub fn transform_to_random(cx: &mut Cx, original: CardUid, rng: RngSel) -> R<Option<AddResult>>;
pub fn transform_to(cx: &mut Cx, original: CardUid, id: CardId) -> R<Option<AddResult>>;
```

## 5. `profile-progress-wongo-points` — non-blocking (`WelcomeToWongos`)

C# members: `SaveManager.Instance.Progress.WongoPoints` (read) and `Owner.ExtraFields.WongoPoints`
(written; `ProgressSaveManager` adds it to the profile when the run ends). 2000 accumulated points
grant `WongoCustomerAppreciationBadge` on the next purchase.

There is no profile in the engine. The event is ported with `progress_wongo_points() == 0` (a fresh
profile): a purchase earns 8/16/32 points, so the badge can never be granted in one run. If cross-run
progress is ever modelled:

```rust
// sts2_core::state::Game (or Run)
/// `SaveManager.Instance.Progress.WongoPoints`
pub progress_wongo_points: i32,
/// `ExtraPlayerFields.WongoPoints`
pub wongo_points_earned: i32,
```

## 6. `event-page-after-player-death` — non-blocking (`SlipperyBridge`, `TabletOfTruth`)

Same as events-a request 5: after lethal damage (or `CreatureCmd.Kill`) these two events `return`
before the next `event::choose_option` by hand.
