# Core requests: relics-event-b

Two files are blocked; each carries `// BLOCKED(core): <id>` at the missing spot. Items 3-7 block nothing.

## 1. `rewards-skipping-disallowed` — blocks `NeowsBones`

C# member: `RewardsSet.WithSkippingDisallowed()` (sets `_disallowSkipping`: "The player must take all the
rewards before the screen is dismissed"), used by `NeowsBones.AfterObtained`:

```csharp
await new RewardsSet(Owner).WithCustomRewards(rewards).WithSkippingDisallowed().Offer();
```

The engine already has the flag internally (`run::rewards::offer_generated(cx, rewards, disallow_skipping)`),
but it is private and `offer_custom` always passes `false`. Wanted:

```rust
// sts2_core::run::rewards
/// `new RewardsSet(player).WithCustomRewards(rewards).WithSkippingDisallowed().Offer()`
pub fn offer_custom_unskippable(cx: &mut Cx, rewards: Vec<Reward>) -> R;
```

Current behaviour: `neows_bones.rs` calls `rewards::offer_custom`, so the two relics are offered but the
player may leave the screen without taking them. Everything else (relic choice on the Rewards stream, the
curse on the Niche stream) is ported and tested.

## 2. `wax-relic-reward` — blocks `ToyBox`

C# call site, `ToyBox.AfterObtained`:

```csharp
RelicModel relicModel = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
relicModel.IsWax = true;
list.Add(new RelicReward(relicModel, Owner));
```

`Reward::Relic { rarity, relic, rng }` identifies the relic by id only and `RelicCmd::obtain` always creates
the instance with `is_wax: false`, so a wax relic cannot be handed out. Wanted:

```rust
// sts2_core::run::types
Reward::Relic { rarity: RelicRarity, relic: Option<RelicId>, rng: Option<RngSel>, wax: bool }
// sts2_core::run::rewards
/// `new RelicReward(relic, player)` for a relic with `IsWax = true`.
pub fn wax_relic(r: RelicId) -> Reward;   // impl Reward
// sts2_core::cmd::relic
/// `RelicCmd.Obtain(relic, player)` for an instance with `IsWax` set (the flag must be set before `AfterObtained`).
pub fn obtain_wax(cx: &mut Cx, id: RelicId) -> R<RelicRef>;
```

Current behaviour: the four relics are offered and obtained as ordinary relics, so they never melt. The
melting half (`AfterCombatEnd`: every 3rd combat melt the first unmelted wax relic) is ported and tested
against a relic whose `is_wax` flag the test sets by hand.

## 3. `relic-obtain-preconfigured` — needed by the *events* that hand out `SeaGlass` / `TouchOfOrobas`

C# call sites (`Orobas`): the event configures a mutable relic and then offers that instance:

```csharp
SeaGlass seaGlass = (SeaGlass)ModelDb.Relic<SeaGlass>().ToMutable();
seaGlass.CharacterId = allCharacter.Id;
list.Add(RelicOption(seaGlass));
// and TouchOfOrobas.SetupForPlayer(player) before RelicOption(touchOfOrobas)
```

`RelicCmd::obtain(cx, id)` creates the instance with `state: [0; 6]` and calls `after_obtained` at once, and
`EventOption::with_relic` / `Reward::relic` carry only a `RelicId`. Wanted:

```rust
// sts2_core::cmd::relic
/// `RelicCmd.Obtain(relic, player)` for a relic whose fields were set beforehand.
pub fn obtain_with_state(cx: &mut Cx, id: RelicId, state: [i32; 6]) -> R<RelicRef>;
// sts2_core::run::event
impl EventOption { pub fn with_relic_state(self, state: [i32; 6]) -> EventOption; } // honoured by choose_ancient_relic
```

The relics are ready for it: `sea_glass::CHARACTER_ID` (slot 0, `CharacterId as i32 + 1`, 0 = unset ->
Ironclad, as the C# fallback does) and `touch_of_orobas::{STARTER_RELIC, UPGRADED_RELIC}` (slots 0/1,
`RelicId as i32 + 1`). `TouchOfOrobas` computes the same values itself when the slots are unset, so only
`SeaGlass` for a character other than Ironclad is unreachable today (and untested for that reason).

## 4. `card-can-be-generated-by-modifiers` (table gap)

`CardModel.CanBeGeneratedByModifiers` (false for `Folly`, `Enthralled`, `CurseOfTheBell`, `Greed`,
`PoorSleep`, `BadLuck`, `SporeMind`, `AscendersBane`) is not in `CardDef`. `NeowsBones` and `SereTalon`
filter the curse pool on it; the list is hard-coded in `helpers_relics_event_b.rs`
(`can_be_generated_by_modifiers`). Wanted: `CardDef::by_modifiers: bool`.

## 5. `card-pool-is-colorless` (table gap)

`CardPoolModel.IsColorless` (true for the Colorless, Token, Event and Deprecated pools) is read by
`PrismaticGem.ModifyCardRewardCreationOptions`; hard-coded in `helpers_relics_event_b.rs::is_colorless_pool`.
Wanted: `CardPoolId::is_colorless(self) -> bool`.

## 6. `relic-is-allowed-at-neow-default`

C# `RelicModel.IsAllowedAtNeow(player)` is `=> IsAllowed(player.RunState)`; `RelicBehavior::is_allowed_at_neow`
defaults to `true` instead of `self.is_allowed(g)`. Any relic that overrides only `is_allowed` is therefore
always allowed at Neow (and in `NeowsBones.GetValidRelics`). Nothing in this package is affected
(`SilverCrucible` / `WingedBoots` only check the player count), but the default should delegate.

## 7. `card-cmd-transform-to-random` (convenience)

`CardCmd.TransformToRandom(original, rng, style)` (`NewLeaf`) has no engine counterpart; it is spelled out as
`CardFactory::create_random_card_for_transform(g, original, false, rng)` + `CardCmd::transform`, which is
what `CardTransformation(original).GetReplacement(rng)` + `Transform` do. Wanted:
`CardCmd::transform_to_random(cx, original, RngSel) -> R<Option<AddResult>>`.
