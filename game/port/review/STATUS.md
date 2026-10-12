# Review findings tracker

| Source | Finding | Severity | Status |
|---|---|---|---|
| core-cards | `ModifyShuffleOrder` ran after draw-pile cards were detached (Perfect Fit on mid-combat shuffles) | MEDIUM | fixed, test `run_layer::perfect_fit_*` |
| core-cards | card var cap 999,999,999 missing | LOW | fixed |
| core-cards | transform scope for a deck card during combat | LOW | left as is, documented at `factory::create_in_scope_of`: in C# the scope only picks which `_allCards` list holds the card; here a combat-scope card is freed with the combat, which must not happen to a deck card. Guard test `review_low::deck_card_transformed_during_combat_survives_the_combat` |
| core-cards | deck-add prevention callbacks not interleaved per card | LOW | left: no content can observe it (no model overrides `ShouldAddToDeck`) |
| core-commands | potions usable while `CanRemovePotions` is false | MEDIUM | fixed, test `run_layer::locked_belt_*` |
| core-commands | `DamageReceived` / `PowerReceived` history actor | LOW | fixed |
| core-commands | `Damage` uses global combat instead of first target's | LOW | left: no content can observe it (no caller passes a target list whose first creature has left combat) |
| core-commands | orb passive no-ops once the orb left the queue | LOW | fixed (`Exec::detached_orb`), test `review_low::orb_removed_during_the_orb_loop_still_fires_its_passive` |
| core-combat | `ready_to_end_turn` cleared/consumed at the wrong points | LOW | fixed |
| core-combat | gold proportion divided by creatures, not monster classes | LOW | fixed |
| core-combat | `AfterSideTurnStart` participants recomputed | LOW | fixed, test `review_low::after_side_turn_start_uses_the_start_turn_snapshot` |
| core-combat | enemy list not re-sorted for slot names outside `Encounter.Slots` | LOW | fixed (`combat::SLOT_UNLISTED`), test `review_low::enemy_with_an_unlisted_slot_name_sorts_to_the_front` |
| core-combat | `CreatureId` was 8 bits | LOW | fixed (16 bits) |
| core-dispatch | choices raised inside `AfterDeath` / `AfterDiedToDoom` / `BeforeSideTurnStart` resolve inline; C# defers them | MEDIUM | fixed for card plays and potion uses (`exec::Parking`), tests `pkg_relics_combat::choice_raised_in_a_death_hook_*`, `parked_death_hook_choice_*`. From `BeforeCombatStart` to the first play phase the original keeps the executor paused: parked there too (`combat::first_turn`). Enemy-turn and later turn-start cases start at once in the original, as here |
| core-dispatch | later listeners run before an earlier listener's pending choice in `BeforeFlush`/`BeforeTurnEnd`/`AfterTurnEnd` | LOW | fixed (`dispatch::joined`, `Deferred::RestOfHook`), test `review_low::turn_end_listeners_after_a_choosing_one_run_before_its_choice_is_answered`. Not modelled: two listeners of one dispatch that both ask a choice are asked inner first (no content does this) |
| core-dispatch | RC scope keyed on combat existence, not the card's combat state | LOW | fixed for `AfterCardChangedPiles` (`dispatch::after_card_changed_piles_in`); no test: the only gameplay listeners are four relics, notified in the same order either way |
| core-dispatch | arena slot reuse can revive a stale card listener within one dispatch | LOW | fixed (`Game::reused_cards` / `hooks::still_listening_at`), test `review_low::listener_snapshot_does_not_revive_a_reused_card_slot`. Not covered: an affliction/enchantment replaced by another on the same card within one dispatch |
| core-run | reward hooks ran after encounters that give no rewards | MEDIUM | fixed |
| core-run | extra combat rewards offered after the last-act boss | MEDIUM | fixed |
| core-run | The Courier: card restock could re-roll the card just bought | MEDIUM | fixed |
| core-run | The Courier: potion restock rolled its price twice (introduced by an earlier wrong "fix") | MEDIUM | fixed |
| core-run | opened-and-closed card reward still reacted to new relics | MEDIUM | fixed, test `run_layer::card_reward_opened_once_*` |
| core-run | treasure hook rewards offered after the relic pick | LOW | fixed; no test (nothing adds treasure rewards, the generated set is always empty) |
| core-run | grab-bag refresh of a rarity without a deque | LOW | fixed, test `review_low::grab_bag_refresh_of_a_rarity_without_a_deque_falls_through` |
| core-run | act-1 `AfterActEntered` fires after Neow | LOW | fixed (`run::flush_act_entered`); no test (only run modifiers listen to the hook) |
| core-run | belt not offered during nested card selections | LOW | fixed: the C# allows it outside combat (`NPotionPopup.RefreshButtons`); `SelectKind::is_selection_overlay`, test `review_low::potion_belt_is_usable_under_a_selection_overlay_outside_combat` |
| content-ironclad | no findings (126 files) | - | - |
| content-silent | 2 LOW, unreachable (Shadowmeld 2^50, Nightmare null) | LOW | left: no content can observe the first; the original would crash on the second |
| content-defect | no reachable findings (127 files) | - | - |
| content-necrobinder | 2 LOW, unreachable (Misery clone of stateful debuffs, Spur null Osty) | LOW | left: no content can observe the first; the original would crash on the second |
| content-regent | RoyaltiesPower (and HeistPower) pushed extra rewards past event combats | MEDIUM | fixed (`run::add_extra_reward`) |
| oracle | run setup, unknown-room odds, room rewards, card factory, relic pulls, treasure, potions, merchant inventories: Rust matches original code on 800 + 320 scripted cases | - | verified (`golden_run` tests) |
| oracle | Courier card restock, Courier potion restock price, last-act boss extras | MEDIUM | fixed (same as core-run findings); goldens now pass |
| oracle | restock of a potion slot when another slot holds the same potion | MEDIUM | fixed (`shop::purchase_listed`) |
| content-cards-shared | Nimble read the static `gains_block`, ignoring Mad Science's dynamic value | MEDIUM | fixed |
| content-powers-overgrowth | 3 LOW, unreachable (null-dereference paths the port skips) | LOW | left: the original would crash there |
| content-monsters-ud-hive | 1 LOW (SuckPower prunes a copy of attack results) | LOW | fixed (`after_attack` gets the command itself), test `pkg_monsters_underdocks::suck_power_prunes_*` |
| content-glory-misc | no findings (143 files) | - | - |
| content-relics-cr | no findings (121 files) | - | - |
| content-relics-ev | buying a potion with a full belt opened a discard prompt (C# just fails) | LOW | fixed |
| content-events | combat-layout events (PunchOff, TheLanternKey, TheArchitect) did not roll enemy HP on the Niche stream at room entry, shifting the stream for the rest of the run when no fight followed | HIGH | fixed (`EventBehavior::combat_layout_encounter`, `combat::preroll_encounter_hp`), test `run_layer::combat_layout_events_*` |
| content-events | Wongo badge unreachable (cross-run profile points are taken as 0) | LOW | left: needs a player profile |
| notes | `LastingCandy.is_allowed` omits the `Ironclad && NumberOfRuns == 0` exclusion | LOW | left: needs a player profile |
| notes | `CubexConstruct` starts without its 13 block: matches the decompiled code, not confirmed against the running game | LOW | unverified |
| notes | `CardCmd::enchant` skips `FinalizeUpgradeInternal` and the `CardsEnchanted` history entry | LOW | not applicable: the engine has no upgrade-preview state, and `MapHistoryEntry` keeps only what gameplay reads |
| notes | Foul Potion is usable in a merchant room while the inventory screen is open (C# requires it closed) | LOW | equivalent: the inventory is a screen the player opens and closes freely, so the same game states are reachable |
| notes | `PossessStrengthPower` / `PossessSpeedPower` truncate the stolen amount to an integer | LOW | left: power amounts are whole |
| notes | `SandboxCombat::Monsters` takes ids, so `Exoskeleton` / `Myte` (slot-dependent) can only be fought through their encounters | LOW | fixed: `SandboxCombat::Spawns { layout, spawns }` borrows an encounter's slots (`Combat::slot_layout`), test `review_low::sandbox_spawns_in_an_encounters_slots_move_like_the_encounter` |
| core-dispatch | deferral of a death-hook choice during the first turn's `StartTurn` | LOW | fixed (`combat::first_turn`, `Parking::resumable`), test `review_low::death_hook_choice_in_the_first_turn_waits_for_the_play_phase` (the state is arranged by the test: no content reaches it) |
