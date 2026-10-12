# Content review: `relics-combat` + `relics-run`

Reviewer scope: 67 files of `relics-combat` and 54 files of `relics-run` (53 relics + `ReptileTrinketPower`),
plus `crates/sts2-content-relics/src/helpers_relics_run.rs`. Every file was read in full (C# header against
Rust body). No tests were run; conclusions come from reading the code.

## Findings

**None.** No file in either package was found to behave differently from its C# class.

What was checked beyond the statement-by-statement comparison:

- **Table values.** Rarity, `allowed_in_shops`, `upon_pickup`, and every `CanonicalVars` entry (key, base value,
  `ValueProp`) of all 120 relics were compared mechanically against the C# headers
  (`gen/tables.rs` `RelicDef`). All match, including `IsAllowedInShops => false` for `LuckyFysh`,
  `AmethystAubergine`, `BowlerHat`, `OldCoin`, `TheCourier`, and `HasUponPickupEffect` for the 14 pickup relics.
- **Hook coverage.** Every hook named in a "Hooks overridden in C#" header is either inside the file's
  `hooks! { }` block or carries a `DROPPED(...)` comment; each dropped hook was confirmed to contain only
  `Flash()` / `Status` / `InvokeDisplayAmountChanged` / button text. `IsAllowed`, `AfterObtained`, `IsUsedUp`
  are `RelicBehavior` methods in every file that needs them. The only hook with no C# counterpart is
  `PenNib::after_combat_end` (see verdicts).
- **Engine dispatch sites the relics depend on** (read in `sts2-core`, compared with `Hook.cs` and the callers):
  - `modify_block` / `after_modifying_block_amount` (Vambrace): modifier list built as in `Hook.ModifyBlock`.
  - `before_power_amount_changed` runs before `modify_power_amount_given` in both `PowerCmd.Apply` paths (UnsettlingLamp).
  - `after_preventing_block_clear` / `after_preventing_death` call only the preventer (SturdyClamp, LizardTail).
  - `CardPileCmd::add_many`: `after_card_changed_piles` fires for deck additions, after
    `modify_card_being_added_to_deck` (LuckyFysh, BookOfFiveRings, eggs).
  - `CardFactory.CreateForReward`: `ModifyCardRewardCreationOptions` per card on the caller's options object,
    then `TryModifyCardRewardOptions` + `...Late` unless `NoModifyHooks` (DingyRug, LastingCandy, eggs, LavaLamp, WingCharm).
  - `should_refill_merchant_entry` (any), `should_disable_remaining_rest_site_options` (all),
    `should_force_potion_reward` (any), `modify_merchant_price` (chained, truncated by the caller),
    `modify_rest_site_heal_amount`, `modify_unknown_map_point_room_types`, `after_gold_gained` from `PlayerCmd::gain_gold`.
  - Combat room entry: the draw pile is populated and shuffled before `after_room_entered` (StoneCracker, GhostSeed).
  - Merchant purchase order: pay, restock or clear, `after_item_purchased`, then `UpdateEntries`
    (`MerchantEntry.OnTryPurchaseWrapper`).
- **Helpers**: `CardCmd::upgrade(_many)` skips non-upgradable cards and returns when combat is ending, as the C#;
  `cost_with_modifiers` / `costs_energy_or_stars` match `GetWithModifiers` / `CostsEnergyOrStars` (MummifiedHand);
  `stable_shuffle_cards` sorts then Fisher-Yates like `StableShuffle` (StoneCracker, WarPaint, Whetstone);
  `Prefs::range` is non-cancelable (GnarledHammer, Kifuda); `EggRelicHelper.UpgradeValidCards` matches
  `helpers::upgrade_valid_cards`; `RoomType.IsCombatRoom()` is Monster/Elite/Boss; `IsBeforeAct3TreasureChest`
  is `TotalFloor < 41` in single player.
- **RNG streams**: `CombatTargets` (Kusarigama, ParryingShield), `CombatCardSelection` (MummifiedHand up to four
  `NextItem`, StoneCracker), `CombatCardGeneration` (Toolbox, VexingPuzzlebox), `Niche` (RoyalStamp, WarPaint,
  Whetstone, WingCharm), player `Rewards` through `create_for_reward` (LastingCandy). All as in the C#.

## Non-behavioural remarks

- `lasting_candy.rs` lines carrying `NOTE(core relics-run#2)` are stale: the engine now passes the options object
  modified by Dingy Rug to `try_modify_card_reward_options` (`rewards.rs` `create_for_reward_mut`), so the
  comment describes a divergence that no longer exists.
- `port/core_requests/relics-run.md` is stale in all three entries (see verdicts).

## Files reviewed with no finding

### relics-combat (67)

akabeko, anchor, art_of_war, bag_of_marbles, bag_of_preparation, beating_remnant, bellows, black_blood, blood_vial,
book_of_five_rings, bread, candelabra, captains_wheel, centennial_puzzle, chandelier, chemical_x, cloak_clasp,
divine_destiny, festive_popper, gambling_chip, game_piece, gremlin_horn, happy_flower, horn_cleat, ice_cream,
infused_core, intimidating_helmet, joss_paper, kunai, kusarigama, lantern, letter_opener, lizard_tail, lucky_fysh,
meat_on_the_bone, mercury_hourglass, miniature_cannon, mummified_hand, mystic_lighter, nunchaku, orichalcum,
ornamental_fan, parrying_shield, pen_nib, pendulum, petrified_toad, phylactery_unbound, pocketwatch, rainbow_ring,
razor_tooth, red_mask, ring_of_the_drake, ringing_triangle, ripple_basin, screaming_flagon, shuriken,
sparkling_rouge, strike_dummy, sturdy_clamp, the_abacus, toolbox, tungsten_rod, tuning_fork, unceasing_top,
unsettling_lamp, vambrace, vexing_puzzlebox.

### relics-run (54)

reptile_trinket_power (powers crate), amethyst_aubergine, belt_buckle, bowler_hat, bronze_scales, burning_sticks,
cauldron, dingy_rug, dollys_mirror, dragon_fruit, eternal_feather, frozen_egg, ghost_seed, girya, gnarled_hammer,
gorget, juzu_bracelet, kifuda, lasting_candy, lava_lamp, lees_waffle, mango, meal_ticket, membership_card,
miniature_tent, molten_egg, oddly_smooth_stone, old_coin, orrery, pantograph, pear, permafrost, planisphere,
potion_belt, prayer_wheel, punch_dagger, regal_pillow, reptile_trinket, royal_stamp, shovel, sling_of_courage,
stone_calendar, stone_cracker, strawberry, the_courier, tiny_mailbox, toxic_egg, vajra, venerable_tea_set,
war_paint, whetstone, white_beast_statue, white_star, wing_charm; plus `helpers_relics_run.rs`.

## Verdicts on the porter's unsure items

### relics-combat

| Item | Verdict |
|---|---|
| `UnsettlingLamp`: `GetTypeForAmount` re-implemented, `power_type` called with a dummy `PowerRef` | Correct. `type_for_amount` matches `PowerModel.GetTypeForAmount`. `Type` is overridden only by `TemporaryStrength/Dexterity/FocusPower`, and `temporary_power!`'s `power_type` ignores the ref. No need to block. |
| `UnsettlingLamp`: `power.IsVisible` dropped | Correct. `IsVisibleInternal` is never overridden, and `IsVisible` returns it when the target is an enemy, which the preceding side check guarantees. |
| `UnsettlingLamp._doubledPowers` as one slot | Correct. Adding sets `TriggeringCard`, which blocks further adds until the combat-boundary reset; the list is only read by `HasDoubledTemporaryPowerSource`. |
| `PenNib` `STALE` sentinel and the extra `after_combat_end` | Equivalent to the dangling C# reference: non-null, equal to no later card, replaced at the next tenth attack. Combat cards are only freed in `combat::dispose`, so a uid cannot be reused within a combat. |
| `Vambrace` / `UnsettlingLamp` uid + 1 encoding | Fine, for the same reason; both are reset at combat start and end as in the C#. |
| `MiniatureCannon` / `StrikeDummy` owner check dropped | Fine in single player. |
| `PenNib` null dealer passes when there is no Osty | Literal port; matches. |
| `Orichalcum.BeforeSideTurnEnd` without a participants check; `Nunchaku` / `TuningFork` counting outside `IsInProgress`; reset points of `OrnamentalFan`, `Kusarigama`, `LetterOpener` | All match the C#. |
| `Bread.ModifyMaxEnergy` outside combat | Matches (`PlayerCombatState == null` adds the energy). |
| `BeatingRemnant._damageReceivedThisTurn` as `i32` | Fine: only integer `UnblockedDamage` is summed. |
| `IsAllowed` of `BookOfFiveRings` / `LuckyFysh` reads `run::total_floor_of` | Same value as `g.total_floor`, which `enter_map_coord` sets from the history right after the push; C# `TotalFloor` is the same history sum. Consistent with the other relics' `run::is_before_act3_treasure_chest`. The moment the grab bag evaluates `IsAllowed` is engine code and was not reviewed here. |
| `LuckyFysh.IsAllowedInShops` table value | Verified `allowed_in_shops: false`. |
| `InfusedCore` `BlockingPlayerChoiceContext` | Dropping it is right; `OrbCmd.Channel<LightningOrb>` raises no choice. |

### relics-run

| Item | Verdict |
|---|---|
| `LastingCandy.IsAllowed`: Ironclad with `NumberOfRuns == 0` exclusion not ported | Deliberate; the engine has no unlock state. It differs from the game only on a profile's first-ever Ironclad run. Acceptable, worth a line in the known-divergences list. |
| `LastingCandy` `o.originalCard.Id` | Fine: no non-late listener changes a reward card's id before Lasting Candy runs. |
| `LastingCandy` + `DingyRug` (core request 2) | Resolved in the engine: `create_one_for_reward` now takes `&mut CardCreationOptions`, and `populate_card_reward` stores the modified options back. The `NOTE` in `lasting_candy.rs` is stale. |
| `LastingCandy` single-rarity custom pool assert | Unreachable with real pools; accept. |
| `LavaLamp` `CurrentRoom is CombatRoom` as `g.combat.is_some()` | Fine: `exit_current_rooms` disposes the combat when the room is left, so a later non-combat card reward does not see a stale combat. |
| `LavaLamp.AfterRoomEntered` resets on every room | Matches the C#. |
| `MoltenEgg` extra `CurrentUpgradeLevel >= 1` guard | Ported literally through `skip_upgraded`; matches. |
| Eggs report "modified" unconditionally | Matches the C# (`return true` after `UpgradeValidCards`). |
| `SlingOfCourage` without `is CombatRoom` | Matches. |
| `Pantograph` room type from `cx.combat().room_type` | Fine; `BeforeCombatStart` only runs in a combat. |
| `Planisphere` map point | Matches; sandbox guard is harmless. |
| `RegalPillow` pet half | Fine. |
| `RoyalStamp` `Niche` shuffle before the selection | Literal; the draw happens as in the C#. |
| `GnarledHammer` / `Kifuda` prefs | `Prefs::range(Enchant, 0, N)` is non-cancelable and `with_manual_confirmation()` sets the flag; matches. |
| Core request 1 (`UpdateEntries` discards the egg's replacement) | Resolved: `shop.rs` now writes `list[0]` back to the entry. |
| Core request 3 (potion restock prices twice) | Not supported by the reference source: `MerchantPotionEntry.RestockAfterPurchase` is only `FillSlot(Array.Empty<PotionModel>())`, and `FillSlot` calls `CalcCost()` once. The engine's single `Shops` draw is correct; the request should be closed. The "blacklist built then ignored" observation is accurate and the engine reproduces it. |
| Enchantment `CanEnchant` rules and potions still stubs at porting time | Outside these packages; the relic code calls `CardCmd::can_enchant` at the same points as the C#, so it follows whatever those packages implement. |

## Not reviewed

- The two test files were not run or audited.
- Engine code was read only where a relic's behaviour depends on it (listed above). In particular the relic grab
  bag's use of `is_allowed`, the rest-site option handlers (`Lift`, `Dig`), and `Reward::random_potion`
  population were taken as given.
