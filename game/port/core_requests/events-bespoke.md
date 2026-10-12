# Core requests: events-bespoke (`TheArchitect`, `TinkerTime`, `Trial`, `EndlessConveyor`, `FakeMerchant`, `CrystalSphere`)

One file carries a `// BLOCKED(core)` marker: `FakeMerchant` (item 1). The event is fully live and tested
today; the marker is there because the Foul Potion throw is hosted by the event instead of by the potion.
Items 2-4 block nothing.

## 1. `fake-merchant-foul-potion-thrown` — blocks `FakeMerchant` (and `FoulPotion` in `sts2-content-misc`)

C# members:

- `FakeMerchant.FoulPotionThrown(FoulPotion potion)` (event), called from `FoulPotion.OnUse` when
  `CurrentRoom is EventRoom { CanonicalEvent: FakeMerchant }`.
- `FoulPotion.PassesCustomUsabilityCheck`: outside combat the potion is usable in a `MerchantRoom` and in
  the `FakeMerchant` event while the merchant's inventory screen is closed.

Two things are missing in the framework:

**(a) Potions cannot be used while a room choice is pending.** `Sim::compute_legal` returns only the
choice's `Select`/`Skip` actions when `self.pending` is set, and a shop, an event page and a rest site are
all pending choices for their whole duration. In the C# the potion belt works there (`PotionUsage.AnyTime`).
So today no `Action::UsePotion` can ever reach `FoulPotion.on_use` in a merchant room (+100 gold) or in the
FakeMerchant event; the same holds for every other `AnyTime` potion inside events/shops/rest sites.

**(b) `FoulPotion.on_use` (crate `sts2-content-misc`) cannot call `FakeMerchant` (crate
`sts2-content-events`).**

What the port does now (live, tested): `FakeMerchant::run` raises its merchant screen itself and, when a
`FoulPotion` is in the belt, appends the item `ChoiceItem::Text("FAKE_MERCHANT.THROW_FOUL_POTION")`.
Picking it runs `PotionCmd::on_use_wrapper(cx, potion_uid, None)` (belt slot emptied, `BeforePotionUsed` /
`AfterPotionUsed` hooks, `FoulPotion.on_use`, whose FakeMerchant branch is still a no-op) and then
`FakeMerchant::foul_potion_thrown(cx)` (`StartedFight = true`, rewards = rug + stocked relics,
`EnterCombatWithoutExitingEvent<FakeMerchantEventEncounter>(list, false)`).

Wanted — either of:

1. **Bless the current shape** (no core change): the throw stays an item of the event's screen,
   `FoulPotion.on_use` keeps doing nothing in the FakeMerchant branch and `FoulPotion` is marked done with a
   comment pointing at `fake_merchant.rs`. Then only the markers need to go.
2. **Route it through the potion**, once (a) is solved generally:

   ```rust
   // sts2_core::registry::EventBehavior
   /// `FakeMerchant.FoulPotionThrown(FoulPotion potion)`; only `FakeMerchant` overrides it.
   fn foul_potion_thrown(&self, cx: &mut Cx) -> R { Ok(()) }

   // sts2_core::shared::fake_merchant
   /// Called by `FoulPotion.on_use` in its FakeMerchant branch.
   pub fn foul_potion_thrown(cx: &mut Cx) -> R {
       crate::registry::event_b(EventId::FakeMerchant).foul_potion_thrown(cx)
   }
   ```

   `FakeMerchant` then implements the trait method with the body of its inherent
   `FakeMerchant::foul_potion_thrown` and drops the inline call (and the `Text` item) from `run`.
   Note for whoever does this: the method ends in `event::enter_combat`, i.e. it starts a combat from
   inside `potion::on_use_wrapper`; the wrapper's tail (`hook::after_potion_used`, then
   `if cx.in_combat() { combat::check_for_empty_hand(cx)? }`) would then run with the new combat already
   set up. In the C# `EnterCombatWithoutExitingEvent` only *schedules* the room change
   (`TaskHelper.RunSafely(EnterRoomWithoutExitingCurrentRoom(..))`), so `AfterPotionUsed` logically belongs
   before the combat starts - which is the order the current shape produces.

## 2. `event-flush-enter-hooks` — nothing blocked

`run::event::flush_enter_hooks` is private, and only `choose_option` / `finish` / `enter_combat*` call it.
An event whose first screen is not an `EventOption` page (FakeMerchant's merchant screen, raised with
`cx.choose` and `SelectKind::Shop`) has no way to fire `after_room_entered` + `after_event_started` before
its first decision. `fake_merchant.rs` carries a copy built from public pieces (`state_pending_enter`,
`run::room_info_for`, `hook::after_room_entered`, `event_b(id).after_event_started`). Wanted, either:

```rust
// sts2_core::run::event
pub fn flush_enter_hooks(cx: &mut Cx) -> R;
/// `cx.choose` for a custom event screen: flushes the enter hooks first.
pub fn choose(cx: &mut Cx, req: ChoiceRequest) -> R<Vec<u16>>;
```

(`crystal_sphere.rs` does not need it: its minigame always follows a `choose_option` page.)

## 3. `run-abandon` — nothing blocked

`Trial.DoubleDown` opens `NAbandonRunConfirmPopup`, whose confirmation calls `RunManager.Abandon()`. There
is no `run::abandon`; `trial.rs` sets `cx.g.lost = true` and finishes the event, which
`run::proceed_from_room` turns into `Phase::Finished { victory: false }`. Wanted if abandoning should be
distinguishable from dying:

```rust
// sts2_core::run
/// `RunManager.Abandon()`
pub fn abandon(cx: &mut Cx) -> R;
```

## 4. `event-string-vars` / custom screens — nothing blocked

- `EventState.vars` holds `Dec` only. `EndlessConveyor`'s `CurrentDishTitle` / `LastDishTitle`,
  `CrystalSphere`'s `CurseTitle` and `Trial`'s `TrialStory` / `TrialResult` are `StringVar`s that only feed
  page text; they are not stored. (The dish on offer is readable from the grab option's key.)
- The Crystal Sphere screen is a `SelectKind::Options` request whose `page` string carries what the player
  sees (`CRYSTAL_SPHERE.minigame|<divinations left>|<BIG|SMALL>|<11 rows of 11 chars joined by '/'>`), and
  whose items are `ChoiceItem::Text` (`"CRYSTAL_SPHERE.minigame.TOOL_SMALL"` / `"..TOOL_BIG"`, then
  `"CELL x,y"` per fogged cell). If agents or the TUI should get this in structured form, a
  `ChoiceItem::Cell { x: u8, y: u8 }` variant and a grid view in `EventState` would be the request; the
  event works without them.
