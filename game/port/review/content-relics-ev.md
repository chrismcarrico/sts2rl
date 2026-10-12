# Content review: `relics-event-a` + `relics-event-b`

Reviewer scope: all 137 files of the two packages (75 + 62; 136 relics and `DiamondDiademPower`), the two
package helpers (`helpers_relics_event_a.rs`, `helpers_relics_event_b.rs`), the ancient setup code in
`sts2-content-events/src/{darv,orobas,helpers_events_ancient}.rs`, and the engine functions these relics rely on
(`cmd/card_select.rs`, `cmd/card.rs` enchant/transform, `run/rewards.rs`, `run/relic_bag.rs`, `run/shop.rs`,
`run/mod.rs` map generation, `run/treasure.rs`, `run/event.rs`, `combat.rs` start/end, `dispatch.rs`).
No test was run; everything below is from reading the code against the C#.

Mechanical checks done for every file:

- Table values (`gen/tables.rs`): rarity, `HasUponPickupEffect`, `IsStackable`, `MerchantCost`, every `CanonicalVars`
  entry and its `ValueProp` compared with the C# header for all 136 relics. No mismatch.
- Every hook listed in "Hooks overridden in C#" is either inside the file's `hooks! { }` block or carries a
  `DROPPED` comment that is presentation only; no `fn` sits outside `hooks!` except `RelicBehavior` methods
  (`after_obtained`, `is_used_up`, `display_amount`, `is_allowed`, `is_allowed_at_neow`, `on_rest_site_option`,
  `on_card_reward_alternative`).
- All 137 files are `PORT-STATUS: done` (the "blocked" lists in the porter notes are stale).

## Findings

### 1. LOW / NEEDS-CHECK: `LordsParasol` with a full potion belt raises discard choices the C# does not

- File: `crates/sts2-content-relics/src/lords_parasol.rs` (Rust body: `shop::purchase_everything(cx)`), engine side
  `crates/sts2-core/src/run/shop.rs` `purchase_everything` (l. 367-379) and the `ShopEntryInfo::Potion` arm of
  `purchase_listed` (l. 308-314).
- C#: `LordsParasol.PurchaseEverything`, `foreach (MerchantPotionEntry potionEntry in inventory.PotionEntries)
  await potionEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true)`; `MerchantPotionEntry.OnTryPurchase` calls
  `PotionCmd.TryToProcure` and on failure just reports `FailureSpace` / `FailureForbidden`.
- Situation: the player enters a shop with Lord's Parasol and every potion slot filled.
  - C#: each of the potion entries fails silently, the belt is unchanged, nothing is asked; the flow goes on to the
    card removal.
  - Rust: `purchase` first calls `rewards::make_room_for_potion`, so up to three `DiscardPotion` choices are raised
    (skippable). If one is answered, a belt potion is discarded and the shop potion is taken, an outcome the C#
    purchase loop cannot produce on its own. With Sozu as well, the choice is still raised and a discarded potion
    is lost for nothing, because `should_procure_potion` is only checked afterwards (C# checks it first and never
    touches the belt).
- This is the engine's "the belt stays usable on shop screens" modelling applied to an automatic purchase. Whether
  the player can really discard from the top bar during the Parasol animation is what needs checking; if not, the
  Parasol path should pass through without the make-room step. Not a defect of the relic file itself.

No HIGH or MEDIUM finding.

## Files reviewed with no finding

`relics-event-a` (75): diamond_diadem_power, alchemical_coffer, arcane_scroll, archaic_tooth, astrolabe,
beautiful_bracelet, big_mushroom, biiig_hug, bing_bong, black_star, blessed_antler, blood_soaked_rose, bone_tea,
booming_conch, brilliant_scarf, byrdpip, calling_bell, choices_paradox, chosen_cheese, circlet, claws, crossbow,
cursed_pearl, darkstone_periapt, daughter_of_the_wind, delicate_frond, diamond_diadem, distinguished_cape,
dream_catcher, driftwood, dusty_tome, ectoplasm, electric_shrymp, ember_tea, empty_cage, fake_anchor,
fake_blood_vial, fake_happy_flower, fake_lees_waffle, fake_mango, fake_merchants_rug, fake_orichalcum,
fake_snecko_eye, fake_strike_dummy, fake_venerable_tea_set, fiddle, fishing_rod, forgotten_soul, fragrant_mushroom,
fresnel_lens, fur_coat, glass_eye, glitter, golden_compass, golden_pearl, hand_drill, hefty_tablet, history_course,
iron_club, jeweled_mask, jewelry_box, kaleidoscope, large_capsule, lava_rock, lead_paperweight, leafy_poultice,
looming_fruit, lords_parasol (relic file; see finding 1 for the engine helper), lost_coffer, lost_wisp,
massive_scroll, maw_bank, meat_cleaver, mr_struggles, music_box.

`relics-event-b` (62): neows_bones, neows_talisman, neows_torment, new_leaf, nutritious_oyster, nutritious_soup,
paels_blood, paels_claw, paels_eye, paels_flesh, paels_growth, paels_horn, paels_legion, paels_tears, paels_tooth,
paels_wing, pandoras_box, phial_holster, philosophers_stone, pollinous_core, pomander, precarious_shears,
precise_scissors, preserved_fog, prismatic_gem, pumpkin_candle, radiant_pearl, royal_poison, runic_pyramid, sai,
sand_castle, scroll_boxes, sea_glass, seal_of_gold, sere_talon, signet_ring, silken_tress, silver_crucible,
small_capsule, snecko_eye, sozu, spiked_gauntlets, stone_humidifier, storybook, sword_of_jade, sword_of_stone,
tanxs_whistle, tea_of_discourtesy, the_boot, throwing_axe, toasty_mittens, touch_of_orobas, toy_box, tri_boomerang,
velvet_choker, very_hot_cocoa, war_hammer, whispering_earring, winged_boots, wongo_customer_appreciation_badge,
wongos_mystery_ticket, yummy_cookie.

Package-specific points that were checked and agree with the C#:

- **Pickup effects**: selection bounds (`Prefs::transform/remove/upgrade/enchant(n)` = min = max = n; Claws
  `0..6`, not cancelable, manual confirmation; Sea Glass `0..list.Count`), candidate filters
  (`FromDeckForTransformation` = non-Quest and transformable; `FromDeckForEnchantment` = `CanEnchant`; Pael's Tooth
  `IsUpgradable`), RNG streams and draw order (Astrolabe / New Leaf / Pandora's Box: `Rng.Niche`; Leafy Poultice:
  `PlayerRng.Transformations`, strike then defend; Fragrant Mushroom / Sand Castle / War Hammer: `StableShuffle`
  on Niche then `Take`; Fishing Rod: Niche `NextItem`; Neow's Bones: `PlayerRng.Rewards.Shuffle` then Niche curses;
  Scroll Boxes: `PlayerRng.Rewards`, the Claw roll only for Defect; Kaleidoscope: Niche shuffle of the four other
  pools per reward, then one `CreateForReward` each; Alchemical Coffer / Phial Holster / Delicate Frond:
  `CombatPotionGeneration`), curse pool (`CanBeGeneratedByModifiers` exclusions match the eight C# overrides,
  ordered by id), order of effects (Calling Bell curse before rewards, Large Capsule relics before cards,
  Precarious Shears removal before damage, Preserved Fog removal before Folly, Distinguished Cape max HP before
  cards, Sere Talon curses before wishes).
- **Rewards offered**: Calling Bell (Common / Uncommon / Rare relic), Glass Eye (C, C, U, U, R card rewards, uniform
  odds, `NoRarityModification`), Lost Coffer, Small Capsule, Toy Box (four wax relics), Neow's Bones (two relics,
  unskippable; the 28-entry `NEOW_ALL_POSSIBLE_OPTIONS` list matches `Neow.AllPossibleOptions` order and content),
  Kaleidoscope (specific cards, custom empty reroll options), Dream Catcher (`ForRoom(Monster)`, 3 cards).
- **Ancient-configured relics**: the slot layouts (`dusty_tome::ANCIENT_CARD` = card id + 1,
  `sea_glass::CHARACTER_ID` = character id + 1, `touch_of_orobas::{STARTER_RELIC, UPGRADED_RELIC}` = relic id + 1)
  agree with `helpers_events_ancient.rs`; Darv draws the Dusty Tome card from `PlayerRng.Rewards` at option
  generation, after `Rng.NextBool()`; Orobas sets the Sea Glass character from its own RNG and offers Touch of
  Orobas / Archaic Tooth only when their `SetupForPlayer` condition holds; the `TRANSCENDENCE_UPGRADES` and
  `RefinementUpgrades` tables are identical in both crates and to the C#.
- **`IsAllowed` / `IsAllowedAtNeow`**: Massive Scroll false, Silver Crucible / Winged Boots true (single player),
  Scroll Boxes `CanGenerateBundles && base`, Kaleidoscope true under the all-characters-unlocked assumption; no
  other relic in the two packages overrides either.
- **Run-level hook call sites**: `AfterRoomEntered` fires in the engine for combat (after setup, before the
  combat is in progress, also for event combats), event, rest site, shop (after the inventory exists) and treasure
  rooms, as in the C# room classes; `AfterCreatureAddedToCombat` fires only from `CreatureCmd.Add` (not for the
  initial enemies), so Philosopher's Stone does not double up; map generation runs `ModifyGeneratedMap` for all
  listeners, then `...Late`, then `AfterMapGenerated`, so Golden Compass replaces the map before Fur Coat marks
  it; `map::golden_path()` equals `GoldenPathActMap` (16 rooms, single player); `ShouldGenerateTreasure` is read
  after the treasure room's `AfterRoomEntered`; `AfterModifying*` hooks are only delivered to the listeners that
  reported a modification (Silken Tress, Silver Crucible, Wongo's Mystery Ticket, Pollinous Core, Throwing Axe).
- **Fur Coat**: `new Rng(Owner, Id)` seed, `GetAllMapPoints` column-major order, Monster / Elite filter (`pointType`
  5 or 6), `UnstableShuffle`, `Take(7)`, re-roll only when a stored coordinate is missing or no longer a combat
  point, and the coordinate packing (7 coords in 4 slots) are right.

## Verdicts on the porter's unsure items

`relics-event-a`:

- `enchant_with_clone_of` (Archaic Tooth, Claws): fine. C# clones the enchantment, then `CardCmd.Enchant` runs
  `EnchantInternal` + `ModifyCard`; the port enchants fresh with the original's amount and copies `state` /
  `disabled`. Same result unless an `on_enchant` reads its own instance fields, which none is known to do.
- `MawBank` base-room test (`run().room_type == room.room_type`): correct for every reachable case. A combat
  started inside an event has the encounter's room type (Monster / Elite / Boss), never Event, so it is not taken
  for the base room.
- `BoomingConch` reading the room type from the combat: correct (`CombatRoom.RoomType` is the encounter's).
- `LeafyPoultice` rolling both replacements before removing: correct; `CreateRandomCardForTransform` depends only
  on the original card.
- `Kaleidoscope` pool order: correct. `StableShuffle` sorts by `ModelId` (ordinal entry) before shuffling, so only
  the sorted order matters, and the constant is in that order.
- `FurCoat` RNG and the dropped `Quests` filter: correct (see above).
- `HandDrill` pet-owner test: correct for one player.
- `DustyTome` fallback draw at pickup: no longer relevant; Darv presets the slot. The fallback only runs for a tome
  obtained outside Darv, where the C# would throw on a null `AncientCard`.
- `FakeStrikeDummy` dropped guard, `BingBong._cardsToSkip` dead state, `FresnelLens` double enchant, `Claws` unused
  RNG stream, `MusicBox._cardBeingPlayed` not cleared: all read as the porter describes and are ported as written.
- Tests that only assert an enchantment is attached: not a behaviour difference.

`relics-event-b`:

- `PaelsTooth` storing pile-less run copies instead of `SerializableCard`s: behaves the same (selection order
  by ordinal `Id.Entry`, one `PlayerRng.Rewards.NextItem` per combat end, upgrade if upgradable, add to deck,
  remove the entry). Six slots suffice for five cards.
- `PaelsEye.AfterObtained` (`IsPartOfPlayerTurn`): correct; `_playersTakingExtraTurn` cannot exclude the only
  player.
- `PaelsLegion` negative cooldown and no pet lookup: correct as written.
- `PaelsClaw` enchanting every eligible card: matches the C# literally.
- `TheBoot` null dealer equal to a missing Osty: matches the C# literally (`Player.Osty` is the pet even when dead,
  as is `g.osty()`).
- `WingedBoots` `CurrentRoomCount > 1` as "combat started by an event": correct; `after_combat` is reset when the
  next map point is entered.
- `PhialHolster` / `ScrollBoxes` `expect`s: the C# would throw at the same points.
- `NeowsBones` copied option list: in sync with `Neow.cs`.
- `SeaGlass` only tested for the default: the non-default path (Orobas slot) reads correctly.
- `PaelsFlesh` display approximation, `PumpkinCandle` sandbox note: display / test-setup only.
- "Known fallout" (`events_basic.rs` Neow test and Scroll Boxes): a test issue outside the package; not checked.

## Not reviewed

Nothing in the two packages was skipped. Engine functions were read only as far as these relics depend on them;
card-reward generation internals (`rewards::create_for_reward`, upgrade / rarity rolls), `CardCmd::transform_many`
internals and `PowerCmd::apply` before the combat is in progress were taken as given.
