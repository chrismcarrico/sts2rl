# Content review: powers-shared, monsters-misc, monsters-overgrowth

Reviewer pass over 121 files (40 + 24 + 57). Every file's Rust body was compared with the C# header
above it. No HIGH or MEDIUM divergence was found. Three LOW findings, all unreachable today.

How the review was done, so the "no finding" verdicts can be weighed:

- Every file was read. `GenerateAnimator` bodies and SFX/VFX/wait lines were skipped as presentation.
- Static data was checked mechanically against the C# headers:
  - HP ranges of all 44 monsters (`tables.rs`), including `MysteriousKnight` against `FlailKnight.cs`.
  - Room type, `IsWeak`, tags and slots of all 29 encounters.
  - Type, stack type, instance type, `AllowNegative`, `OwnerIsSecondaryEnemy` and canonical vars of all 47 powers.
  - Every `AscValue` move constant of the 29 monsters that have any (scripted diff of name, level and both values: no difference).
- Engine functions the ports depend on were read and compared with the C#: `monster.rs` (whole file, against
  `RandomBranchState`, `ConditionalBranchState`, `MoveState`, `MonsterMoveStateMachine`, `MonsterModel.RollMove/SetMoveImmediate/PerformMove`,
  `Creature.StunInternal`), `cmd/power.rs` (whole file, against `PowerCmd` and `PowerModel.GetTypeForAmount/ApplyInternal/ShouldRemoveDueToAmount`),
  the turn flow in `combat.rs` (participants of the turn hooks, `SwitchSides`, `ExecuteEnemyTurn`, combat start order),
  `dispatch.rs` (`modify_damage`, `modify_hp_lost`, `modify_power_amount_received`, `is_ending`, `is_over_or_ending`, listener suppression),
  `cmd/attack.rs` `execute`, `CardCmd::afflict`, `CreatureCmd::{gain_block, heal, add, escape}`, `shared/{multipliers,temporary,swipe}.rs`.
- **Not done:** no test was run. Engine code outside the functions listed above was not reviewed (it belongs to the core reviews).

## Findings

### LOW

**L1. `LeadershipPower`: null dealer returns 0 where the C# throws.** CERTAIN, unreachable today.
- File: `crates/sts2-content-powers/src/leadership_power.rs`, C# line 18 (`Owner.Side != dealer.Side`), Rust lines 40-41.
- Situation: a creature owns Leadership and damage with a null dealer is computed (Strangle, Galvanic, any `CreatureCmd.Damage(..., null, null)`).
  The C# dereferences the null dealer and throws; the port returns no bonus and continues.
- Nothing in the reference source applies `LeadershipPower`, so this cannot occur in play.

**L2. `HexPower`, `RingingPower`, `TangledPower`: non-player owner is skipped where the C# throws.** CERTAIN, unreachable today.
- Files: `hex_power.rs` (C# lines 27, 48; Rust 113, 122), `ringing_power.rs` (C# 14; Rust 101), `tangled_power.rs` (C# 15, 38; Rust 90, 101).
- Situation: one of these powers is applied to (or removed from) a monster. `Owner.Player.PlayerCombatState` is a null dereference in C#;
  the port does nothing. Only monsters apply these, and only to the player.

**L3. `SandpitPower.AfterRemoved`: `Target` is unwrapped before the `oldOwner.IsDead` short-circuit.** CERTAIN, unreachable today.
- File: `sandpit_power.rs`, C# line 68 (`oldOwner.IsDead || Target.IsDead`), Rust line 201.
- Situation: a Sandpit instance without `Target` is removed from a dead owner. The C# returns at `oldOwner.IsDead` without touching `Target`;
  the port panics on `expect`. The only applier (`TheInsatiable.liquify_move`) always sets `target` before applying.

## Files reviewed with no finding

### powers-shared (37 of 40; the other three are L1-L3)

`artifact_power`, `block_next_turn_power`, `buffer_power`, `chains_of_binding_power`, `confused_power`, `dexterity_power`,
`die_for_you_power`, `disintegration_power`, `draw_cards_next_turn_power`, `energy_next_turn_power`, `fan_of_knives_power`,
`frail_power`, `galvanic_power`, `gravity_power`, `illusion_power`, `intangible_power`, `magic_bomb_power`, `mayhem_power`,
`minion_power`, `no_draw_power`, `parry_power`, `piercing_wail_power`, `plating_power`, `retain_hand_power`, `ritual_power`,
`seeking_edge_power`, `shrink_power`, `smoggy_power`, `strangle_power`, `strength_power`, `swipe_power`, `thorns_power`,
`vigor_power`, `vulnerable_power`, `weak_power`; plus `hex_power`, `ringing_power`, `tangled_power`, `leadership_power`,
`sandpit_power` apart from the LOW items above.

Points checked specifically for this package:

- **Tick timing.** Weak, Vulnerable, Frail and Intangible tick on `side == Enemy` with no owner check, as in C#. Ritual, Territorial, Gravity,
  Strangle, NoDraw, RetainHand, Ringing, Tangled, MagicBomb, Constrict and Shrink use `participants.Contains(Owner)`. The player-side participant
  list is the player only (matches `playersEndingTurn.Select(p => p.Creature)`); the enemy-side list is all creatures on the side.
- **Hook variants.** Plating uses `before_side_turn_end_early`, Disintegration `after_side_turn_end_late`, Sandpit `after_side_turn_start_late`,
  Buffer `modify_hp_lost_after_osty_late`, Intangible and Slippery `modify_hp_lost_after_osty`. All match. No hook is written outside `hooks!`.
- **Artifact.** The type test goes through `type_for_amount_of` with the table type. It gives the same answer as the C# for the cases that matter:
  negative Strength/Dexterity is a debuff, ticking a debuff down is not, infinite Shrink (-1) is a debuff. Decrement runs only for the modifier.
- **Buffer / Intangible.** A model counts as a modifier only when the truncated value changes, as in `Hook.ModifyHpLost`; Buffer is not consumed by a fully blocked hit.
- **Plating.** `turn_number` and `round` advance exactly as `PlayerCombatState.TurnNumber` and `RoundNumber` do in `SwitchSides`.
- **Vigor.** The depth-based stand-in for `AttackCommand` identity is equivalent: `BeforeAttack`/`AfterAttack` are paired and nested in `execute`,
  only card attacks set `ModelSource`, and the never-cleared `commandToModify` is preserved as state 2.
- **Illusion.** `set_revive_move_immediate` matches `SetMoveImmediate(new MoveState("REVIVE_MOVE", ...))`: refused while the current move must be
  performed once, follow-up defaults to the last logged state, the injected state is not logged, intent is Heal. Dead creatures still in combat perform their move.
- **PiercingWail.** `temporary_power!` matches `TemporaryStrengthPower` with `IsPositive = false`.
- **AllCards order** is Hand, Draw, Discard, Exhaust, Play on both sides.

### monsters-misc (24)

Encounters: `battleworn_dummy_event_encounter`, `dense_vegetation_event_encounter`, `fake_merchant_event_encounter`,
`mysterious_knight_event_encounter`, `punch_off_event_encounter`, `the_architect_event_encounter`, `tunneler_normal`.
Monsters: `architect`, `battle_friend_v1`, `battle_friend_v2`, `battle_friend_v3`, `big_dummy`, `byrdpip`, `fake_merchant_monster`,
`multi_attack_move_monster`, `mysterious_knight`, `one_hp_monster`, `paels_legion`, `single_attack_move_monster`, `ten_hp_monster`,
`the_adversary_mk_one`, `the_adversary_mk_two`, `the_adversary_mk_three`. Power: `battleworn_dummy_time_limit_power`.

- `PunchOffEventEncounter` draws `NextInt(2, 10)` twice in C# order. Its slot constants (0, 1) and `TunnelerNormal`'s (0) match the constants
  now exported by `punch_construct.rs` and `chomper.rs`.
- `FakeMerchantMonster`: `AddBranch(enrage, 3, CannotRepeat)` is the cooldown overload; the port uses `branch_cooldown`.
- `FakeMerchantEventEncounter` now overrides the gold range (300, 300); the "blocked" entry in the notes is stale.

### monsters-overgrowth (57)

Encounters: `bygone_effigy_elite`, `byrdonis_elite`, `ceremonial_beast_boss`, `cubex_construct_normal`, `flyconid_normal`, `fogmog_normal`,
`fuzzy_wurm_crawler_weak`, `inklets_normal`, `mawler_normal`, `nibbits_normal`, `nibbits_weak`, `overgrowth_crawlers`, `phrog_parasite_elite`,
`ruby_raiders_normal`, `shrinker_beetle_weak`, `slimes_normal`, `slimes_weak`, `slithering_strangler_normal`, `snapping_jaxfruit_normal`,
`the_kin_boss`, `vantom_boss`, `vine_shambler_normal`.
Monsters: `assassin_ruby_raider`, `axe_ruby_raider`, `brute_ruby_raider`, `bygone_effigy`, `byrdonis`, `ceremonial_beast`, `crossbow_ruby_raider`,
`cubex_construct`, `eye_with_teeth`, `flyconid`, `fogmog`, `fuzzy_wurm_crawler`, `inklet`, `kin_follower`, `kin_priest`, `leaf_slime_m`,
`leaf_slime_s`, `mawler`, `nibbit`, `phrog_parasite`, `shrinker_beetle`, `slithering_strangler`, `snapping_jaxfruit`, `tracker_ruby_raider`,
`twig_slime_m`, `twig_slime_s`, `vantom`, `vine_shambler`, `wriggler`.
Powers: `constrict_power`, `infested_power`, `plow_power`, `slippery_power`, `slow_power`, `territorial_power`.

- Move graphs: initial state, follow-ups, branch order, repeat type, weights and cooldowns match for every monster. Hit counts and effect order
  inside each move match (attack before block or power in every combined move).
- Encounter RNG: draw count and order match in `FlyconidNormal`, `SlimesNormal`, `SlimesWeak`, `SlitheringStranglerNormal`, `RubyRaidersNormal`.

## Verdicts on the porter's unsure items

### powers-shared

| Item | Verdict |
|---|---|
| `IllusionPower` / `SwipePower` listed as blocked | Stale. The engine now has `set_revive_move_immediate` (Heal intent) and `shared::swipe::steal`. Illusion matches the C#. Swipe's `BeforeDeath` restores the deck copy and adds the reward; the run-layer side of that was not reviewed here. |
| `player == Owner.Player` as `is_player`, `card.Owner.Creature == Owner` as `player_creature() == me.owner` | Correct for one player. |
| `AllCards` on a non-player owner skipped | See L2. Unreachable. |
| `LeadershipPower` null dealer | See L1. Unreachable. |
| `ArtifactPower`: `IsVisible` dropped, type from the table | Correct. No class overrides `IsVisibleInternal`. Only the three `Temporary*` bases have a non-constant `Type`, and the table carries the per-subclass value. |
| `VigorPower` command identity, stale `commandToModify` | Correct; matches the C# literally. |
| `GravityPower` / `StranglePower` duplicate-key assert | Correct (`Dictionary.Add` throws). |
| `DieForYouPower.ShouldAllowHitting` answers for every creature | Correct, literal. |
| `IllusionPower.ShouldPowerBeRemovedOnDeath` answers for every creature; `ITemporaryPower` as `base != None` | Correct. The only `ITemporaryPower` implementers are the three `Temporary*` bases. |
| `ChainsOfBindingPower` relies on the player being the history actor | Correct. `CardAfflictedEntry` uses `card.Owner.Creature`; the engine records the player. |
| `SandpitPower.AllAffectedCreatures` uses `combat().pets` | Correct for one player. See L3 for the unwrap order. |
| `PlatingPower.AfterApplied` dropped | Correct: it sets `Decrement` to the player count, 1. |
| `RitualPower.AfterApplied` only on first attach | Correct: `AfterApplied` is called from `Apply(power, ...)`, not from `ModifyAmount`. |
| `ThornsPower` retaliates before the hit, also on blocked hits | Correct, literal (`BeforeDamageReceived`). |
| `MagicBombPower` uses the owner as dealer | Correct, literal. |

### monsters-misc

| Item | Verdict |
|---|---|
| `MysteriousKnight` reuses FlailKnight's graph | Correct. FlailKnight overrides nothing else that matters; HP row equals FlailKnight's (108 / 101). |
| `PunchOffEventEncounter`, `TunnelerNormal` slot numbers unverified | Verified: they match the constants in `punch_construct.rs` and `chomper.rs`. |
| `TheAdversaryMkOne` applies Artifact 0 | Correct: `Apply(power, target, 0, ...)` returns on a zero amount, so it starts without Artifact. |
| `new MoveState(id, move)` without intents is an empty list | Correct. |
| `BattlewornDummyTimeLimitPower` writes `encounter_state[1]` | Correct; the run copies it to `last_encounter_state` when the combat ends. |
| `FakeMerchantMonster` cooldown overload | Correct. |
| `BattlewornDummyEventEncounter` listed as blocked | Stale: `enter_combat_with` passes the setting through `pending_encounter_state` before `generate_monsters` runs. |

### monsters-overgrowth

| Item | Verdict |
|---|---|
| Unreachable states (`Inklet` INIT_RAND, `PhrogParasite` RAND, `CeremonialBeast` STUN_MOVE) | Correct. Leaving INIT_RAND out is safe: it is not in the C# state list either. |
| `AddBranch` overloads | Correct: `(state, int, MoveRepeatType)` is a cooldown (Flyconid 3 and 2), `(state, int)` is max repeats (TwigSlimeM 2), the lambda form is a constant weight (Fogmog 0.4 / 0.6). |
| `DebuffIntent(strong: true)` as `Intent::Debuff` | Fine; display only. |
| `InfestedPower` builds Wrigglers with `create_creature` + `add_created` | Correct: `StartStunned` must be set before `SetUpForCombat` picks the initial state, and this is the same sequence as `CreatureCmd.Add(monster, ...)`. |
| `PlowPower`: temporary Strength by table base, plain stun for other owners | Correct. |
| `Wriggler` panics without a matching slot | Correct: the C# conditional state throws. |
| `SlowPower` counts every card play, multiplier only against its owner | Correct, literal. |
| `RubyRaidersNormal` dictionary key order | Correct: insertion order for a dictionary with no removals. |
| `SlitheringStranglerNormal`, `SlimesWeak` draw counts | Correct. |
| **`CubexConstruct` starts without its 13 block** | The port matches the decompiled code. `StartCombatInternal` calls `AfterCreatureAdded` before `IsInProgress = true`, `IsOverOrEnding` is `!IsInProgress` at that point, and `CreatureCmd.GainBlock` returns 0 on `IsOverOrEnding` with no `IsStarting` exemption (the exemption exists only in `Hook.IterateCombatHookListeners`). Whether the shipped game shows 13 block on turn 1 cannot be settled from the source; if it does, the fix belongs in the engine's `gain_block` guard, not in this file. |
| Flyconid can break its own cooldowns | Correct: with all weights 0, `NextFloat(0)` gives 0 and the first branch is returned on both sides. |
| `PhrogParasite` fixed order, `TrackerRubyRaider` single Frail, `KinFollower` slot1 dance, `BygoneEffigy` SLEEP_MOVE_2 unreachable | All match the C#. |
