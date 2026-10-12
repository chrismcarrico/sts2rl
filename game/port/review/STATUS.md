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
| core-run | reward hooks ran after encounters that give no rewards | MEDIUM | fixed |
| core-run | extra combat rewards offered after the last-act boss | MEDIUM | fixed |
| core-run | The Courier: card restock could re-roll the card just bought | MEDIUM | fixed |
| core-run | The Courier: potion restock rolled its price twice (introduced by an earlier wrong "fix") | MEDIUM | fixed |
| core-run | opened-and-closed card reward still reacted to new relics | MEDIUM | fixed, test `run_layer::card_reward_opened_once_*` |
| core-run | treasure hook rewards offered after the relic pick | LOW | open (nothing adds treasure rewards) |
| core-run | grab-bag refresh of a rarity without a deque | LOW | open |
| core-run | act-1 `AfterActEntered` fires after Neow | LOW | open (only modifiers listen) |
| core-run | belt not offered during nested card selections | LOW | open |
| content-ironclad | no findings (126 files) | - | - |
| content-silent | 2 LOW, unreachable (Shadowmeld 2^50, Nightmare null) | LOW | open |
| content-defect | no reachable findings (127 files) | - | - |
| content-necrobinder | 2 LOW, unreachable (Misery clone of stateful debuffs, Spur null Osty) | LOW | open |
| content-regent | RoyaltiesPower (and HeistPower) pushed extra rewards past event combats | MEDIUM | fixed (`run::add_extra_reward`) |
| oracle | run setup, unknown-room odds, room rewards, card factory, relic pulls, treasure, potions, merchant inventories: Rust matches original code on 800 + 320 scripted cases | - | verified (`golden_run` tests) |
| oracle | Courier card restock, Courier potion restock price, last-act boss extras | MEDIUM | fixed (same as core-run findings); goldens now pass |
| oracle | restock of a potion slot when another slot holds the same potion | MEDIUM | fixed (`shop::purchase_listed`) |
| content-cards-shared | Nimble read the static `gains_block`, ignoring Mad Science's dynamic value | MEDIUM | fixed |
| content-powers-overgrowth | 3 LOW, unreachable (null-dereference paths the port skips) | LOW | open |
| content-monsters-ud-hive | 1 LOW (SuckPower prunes a copy of attack results) | LOW | fixed (`after_attack` gets the command itself), test `pkg_monsters_underdocks::suck_power_prunes_*` |
| content-glory-misc | no findings (143 files) | - | - |
| content-relics-cr | no findings (121 files) | - | - |
| content-relics-ev | buying a potion with a full belt opened a discard prompt (C# just fails) | LOW | fixed |
| content-events | combat-layout events (PunchOff, TheLanternKey, TheArchitect) did not roll enemy HP on the Niche stream at room entry, shifting the stream for the rest of the run when no fight followed | HIGH | fixed (`EventBehavior::combat_layout_encounter`, `combat::preroll_encounter_hp`), test `run_layer::combat_layout_events_*` |
| content-events | Wongo badge unreachable (cross-run profile points are taken as 0) | LOW | open (no profile state) |
