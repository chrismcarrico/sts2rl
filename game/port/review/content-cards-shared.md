# Content review: cards-shared

Scope: 166 files (138 cards in `crates/sts2-content-cards-shared/src/`, 28 powers in
`crates/sts2-content-powers/src/`). Every file was read and its Rust body compared with the C# header.
Static data (cost, type, rarity, target, keywords, tags, X-cost, `MaxUpgradeLevel`,
`CanBeGeneratedInCombat`, `GainsBlock`, `HasTurnEndInHandEffect`, multiplayer constraint, vars,
upgrade deltas/cost/keywords; power type/stack/instance/vars) was compared against
`gen/cards.rs` / `gen/tables.rs` for all 138 cards and 28 powers: no mismatch.

No test was run; every statement below comes from reading the code.

## Findings

### 1. MEDIUM, CERTAIN - `MadScience.GainsBlock` (dynamic) is never consulted: Nimble cannot enchant a Skill Mad Science

- C#: `MadScience.cs` line 52 (`GainsBlock => TinkerTimeType == CardType.Skill`), consumed by the only
  reader of `GainsBlock` in the game, `Nimble.CanEnchant` (`base.CanEnchant(card) && card.GainsBlock`).
- Rust: `crates/sts2-content-cards-shared/src/mad_science.rs` lines 291-293 implement
  `CardBehavior::gains_block` correctly, but nothing calls `CardBehavior::gains_block` outside the
  tests. `crates/sts2-content-misc/src/enchantments/nimble.rs` line 36 reads the static table instead:
  `g.card(card).def().gains_block`, which is `false` for Mad Science (and for Sovereign Blade).
- Situation: the player builds a **Skill** Mad Science in the Tinker Time event.
  - With the Fresnel Lens relic (`fresnel_lens.rs`, `try_modify_card_being_added_to_deck`): C# adds the
    card with Nimble (its 8 block becomes 8 + Nimble amount); Rust adds it unenchanted.
  - In Self Help Book (`self_help_book.rs`, the Nimble option): C# lists Mad Science as a valid target
    and, if it is the only block-gaining Skill in the deck, enables the option; Rust omits it / locks the option.
- The same static read makes `SovereignBlade.gains_block` (`sovereign_blade.rs` lines 248-250) dead
  code too, but that one is only true in a combat pile with Parry, where nothing applies Nimble, so it
  has no observable effect today.
- Fix location: `nimble.rs` should call `card_b(id).gains_block(g, card)` (the defect is outside this
  package's files, but it is this package's override that is being ignored).

No other behavioural difference was found.

## Things checked specifically (task list) - all consistent

- **End-of-turn-in-hand / on-draw curses and statuses**: `BadLuck`, `Beckon`, `Burn`, `Debt`, `Decay`,
  `Doubt`, `Infection`, `Regret`, `Shame`, `Toxic`, `Wither` use `on_turn_end_in_hand` and have
  `turn_end_in_hand: true` in the table; damage props and dealer (`cardSource.Owner.Creature`) match the
  `CreatureCmd.Damage` overloads. `Regret` counts the hand in `BeforeSideTurnEnd` (before Ethereal
  exhausts, as in `CombatManager.DoTurnEnd`). `Void` uses `AfterCardDrawn`. Unplayable / Ethereal /
  Innate / Eternal / Retain / Exhaust keywords match for every curse and status.
- **`SovereignBlade` / forge**: `cmd/forge.rs` matches `ForgeCmd.cs` (blade lookup excluding dupes,
  create-in-hand when none outside Exhaust, `AddDamage` on all blades including exhausted, `AfterForge`).
  `on_forged` = `AddDamage`; `after_downgraded` restores `CurrentDamage` (10 if never forged) and
  `Repeat` is restored to 1 by the table reset.
- **`Shiv` / `Soul`**: `shared/shiv.rs` and `shared/soul.rs` match `Shiv.CreateInHand` / `Soul.Create`.
- **`ByrdonisEgg`**: pushes `RestOption::Hatch`; `run/rest.rs` obtains Byrdpip as `HatchRestSiteOption` does.
- **`SpoilsMap`**: `run::treasure_extra_gold` matches `OneOffSynchronizer.TryHandleSpoilsMap` and is
  called from `run/treasure.rs` after the chest gold; `map::generate_spoils` was read against
  `SpoilsActMap.cs` (RNG name, point-type counts drawn first, hourglass path generation, treasure
  redirect, boss/start connection, type assignment, `PruneAndRepair`): no difference found. Hook order
  (`ModifyGeneratedMap` -> `Late` -> `AfterMapGenerated`) matches `Hook.cs`.
- **`LanternKey`**: both hooks are dispatched with the run scope (deck cards) and use `CurrentActIndex == 2`.
- **`MadScience` / `TinkerTime`**: slot indices, `CardType` discriminants and `RiderEffect` values
  (0..9, C# enum order) agree on both sides; `CardInst::ty()` goes through `card_type`; the event
  writes both slots before `CardPileCmd.Add`. Rider gate `Sapping || 3..=6` matches the decompiled
  `(uint)(rider - 3) <= 3u`.
- **`Wither` / `Aeonglass`**: `helpers_monsters_glory::wither_fake_upgrade` does the same two writes
  as `wither::fake_upgrade` (slot 0, `Damage += 3`).
- **KnowledgeDemon choice cards**: the table in `knowledge_demon.rs` (card, power, var; `BaseValue`
  for Disintegration, `IntValue` for the others) matches the four `OnChosen` bodies.
- **Random card generation**: pools, filters, stream (`CombatCardGeneration`; `CombatCardSelection`
  for `Anointed`, `HiddenGem`, `SeekerStrike`, `EntropyPower`, `ImprovementPower`; `Shuffle` for
  `BeatDown`, `Catastrophe`; `CombatPotionGeneration` for `Alchemize`), distinct vs independent picks
  and the points where the C# materialises its lazy enumerables all match. `GetDistinctForCombat`
  shuffles eagerly and only creates the cards lazily; every caller here enumerates it exactly once.
- **`CanBeGeneratedByModifiers => false`** (8 curses): reproduced by
  `helpers_relics_event_b::can_be_generated_by_modifiers` with the same 8 ids.
- **Multiplayer-only cards**: 11 cards carry `MpConstraint::MultiplayerOnly` and are filtered out by
  `CardFactory::unlocked_cards` / `filter_for_player_count`.

## Files reviewed with no finding

Cards: alchemize, anointed, apotheosis, apparition, ascenders_bane, automation, bad_luck, beacon_of_hope,
beat_down, beckon, believe_in_you, bolas, brightest_flame, burn, byrd_swoop, byrdonis_egg, calamity,
caltrops, catastrophe, clash, clumsy, coordinate, curse_of_the_bell, dark_shackles, dazed, debris, debt,
decay, discovery, disintegration, distraction, doubt, dramatic_entrance, dual_wield, enlightenment,
enthralled, entrench, entropy, equilibrium, eternal_armor, exterminate, fasten, feeding_frenzy, finesse,
fisticuffs, flash_of_steel, folly, frantic_escape, fuel, gang_up, giant_rock, gold_axe, greed, guilty,
hand_of_greed, hello_world, hidden_gem, huddle_up, impatience, infection, injury, intercept,
jack_of_all_trades, jackpot, knockdown, lantern_key, lift, luminesce, master_of_strategy, maul, mayhem,
metamorphosis, mimic, mind_blast, mind_rot, minion_dive_bomb, minion_sacrifice, minion_strike,
neows_fury, normality, nostalgia, omnislice, outmaneuver, panache, panic_button, peck, poor_sleep,
prep_time, production, prolong, prowess, purity, rally, rebound, regret, relax, rend, restlessness,
rip_and_tear, rolling_boulder, salvo, scrawl, secret_technique, secret_weapon, seeker_strike, shame,
shiv, shockwave, slimed, sloth, soot, soul, sovereign_blade (see finding 1, no effect), splash,
spoils_map, spore_mind, squash, stack, stratagem, sweeping_gaze, tag_team, the_bomb, the_gambit,
thinking_ahead, thrumming_hatchet, toric_toughness, toxic, ultimate_defend, ultimate_strike, void,
volley, waste_away, whistle, wish, wither, wound, writhe.
(`mad_science.rs` itself is a correct port; finding 1 is about its override not being called.)

Powers: automation_power, beacon_of_hope_power, calamity_power, coordinate_power, covered_power,
curious_power, dark_shackles_power, entropy_power, fasten_power, feeding_frenzy_power,
hello_world_power, improvement_power, intercept_power, knockdown_power, mind_rot_power, no_block_power,
nostalgia_power, panache_power, prep_time_power, rebound_power, rolling_boulder_power, sloth_power,
stratagem_power, tag_team_power, the_bomb_power, the_gambit_power, toric_toughness_power,
waste_away_power.

## Verdicts on the porter's notes (`port/notes/cards-shared.md`)

The notes are stale in one respect: `mad_science.rs` and `spoils_map.rs` are no longer blocked (both
are `PORT-STATUS: done`, the engine now has `card_type`, `on_quest_complete`, `generate_spoils`).

| Item | Verdict |
|---|---|
| Multiplayer-only cards and their powers ported literally | OK; unreachable in single player. |
| `player == Owner.Player` -> `creature(me.owner).is_player`, `card.Owner.Creature == Owner` -> `player_creature() == me.owner` | OK. |
| `InterceptPower.Data.coveredCreatures` as a bit set | OK (only `Contains`/`Count` are used); multiplayer only. |
| `ToricToughnessPower` block in 1/10000ths | OK in practice. The C# keeps the full decimal; a difference needs a block value with more than 4 decimals whose later re-modification crosses an integer, which no current modifier chain produces. |
| `SovereignBlade._currentDamage` as `dec_state` + flag | OK; matches the field initialiser 10 and `AfterDowngraded`. `SetRepeats` indeed has no caller. |
| `EntropyPower` composes `TransformToRandom`; skips when the combat is ending | OK. RNG order (replacement drawn after the `IsEnding` check, before removal) matches `CardCmd.Transform`. The C# `.First()` would throw in the skipped case. |
| `Alchemize` `expect` on a null potion | OK (C# would throw on `null.ToMutable()`). |
| `TheBomb` skips a `None` power | OK (C# would throw; only while combat is ending). |
| `Splash` hard-coded character order | OK: `ModelDb.AllCharacters` is Ironclad, Silent, Regent, Necrobinder, Defect, and `UnlockState.Characters` keeps that order. |
| `Rend` `TypeForCurrentAmount` written out; `ITemporaryPower` = `base != None` | OK: matches `PowerModel.GetTypeForAmount`; only the three `Temporary*Power` classes implement `ITemporaryPower`. |
| `Omnislice` `AttackContext` composed by hand | OK: matches `AttackContext.CreateAsync` / `AddHit` / `DisposeAsync`. |
| `SpoilsMap.SpoilsCoord` kept in card state; quests as card ids | OK. In C# the coord is recomputed on load through `ModifyGeneratedMapLate`, so keeping it is equivalent. |
| `Guilty` only counts the deck copy | OK. |
| `LanternKey` has no pile check | OK. |
| `Normality` counts `CardPlaysStarted` (auto-plays included) | OK, literal. |
| `Enthralled` blocks every other manual play while in hand | OK, literal. |
| `HiddenGem` decompiled range checks | OK: `CardType` is None, Attack, Skill, Power, Status, Curse, Quest. |
| `MadScience` panics with `TinkerTimeType == None`; Chaos uses `CardPileCmd.Add` | OK, literal. |
| `Shiv` / `SovereignBlade` `IsMutable && Owner != null` -> `g.in_combat()` | OK. |
| KnowledgeDemon `OnChosen` as free functions | OK; the monster inlines the same apply (free functions are unused outside tests). |
| `RollingBoulderPower` TestMode branch, `HandOfGreed` TestMode block | As decided in `port/testmode_decisions.md`; `HandOfGreed`'s block is VFX only. |
| Dropped members (`SovereignBlade.AfterCardChangedPiles`, the three Flash-only `AfterModifying*` hooks, StringVars, mock fields, `CompleteQuest`) | OK, all presentation / test scaffolding / history. |
| "C# oddities kept" list (Fasten, NoBlock, Calamity, Panache, Maul, Restlessness, Catastrophe, Debris, Doubt/Shame, TheGambit) | All confirmed against the C#. |

## Not reviewed

Nothing in the package was skipped. Engine functions were read only where a class here depends on
them (forge, map generation for Spoils Map, treasure room, card factory, selection commands, cost
modifiers, turn-end hand processing, listener scopes); they were not audited beyond that.
