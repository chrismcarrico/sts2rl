# Review: `necrobinder` package (content port vs decompiled C#)

Scope: all 128 files returned by `portlib.package_files('necrobinder')` (88 cards, 3 potions, the Osty monster,
28 powers, 8 relics), plus the five `helpers_necrobinder.rs` files they call. Each Rust body was compared with the
C# header above it. Engine functions the ports lean on were read in `sts2-core` and compared with the C# they port
where behaviour mattered: `cmd/osty.rs` (`OstyCmd.Summon`), `shared/doom.rs`, `shared/soul.rs`, `shared/temporary.rs`,
`shared/reattach.rs`, `shared/multipliers.rs`, `cmd/attack.rs` (`FromOsty`, `Execute`), `cmd/power.rs`
(`Apply`, `ModifyAmount`, `FindExistingInstanceForStacking`, `GetTypeForAmount`), `cmd/creature.rs` (`Kill`, `Heal`,
`GainBlock`), `cmd/card_select.rs` (`Prefs`, `FromCombatPile`), `card.rs` (cost modifiers, upgrade/downgrade, clone),
`vars.rs` (`Calculate`), `query.rs` (`osty`, `is_osty_alive`, `pet_owner_creature`, history iterators).

Static data: every card row in `gen/cards.rs` (cost, X-cost, type, rarity, target, keywords, tags, vars with props
and `FromOsty`, upgrade deltas, upgrade cost, keyword add/remove, multiplayer constraint) was checked against the C#
constructor / `CanonicalVars` / `CanonicalKeywords` / `CanonicalTags` / `OnUpgrade`; likewise the potion, relic,
power (`Type`, `StackType`, `InstanceType`, `AllowNegative`, temporary base) and Osty HP rows in `gen/tables.rs`.
No mismatch found.

Tests were not run (nothing needed confirming by execution).

**Result: no HIGH or MEDIUM finding. Two LOW findings, both in situations that cannot arise in the current game.**

---

## Findings

### LOW-1. `Misery`: copied debuff loses per-instance `DynamicVars` (and any plain fields) of the original — CERTAIN (code difference), unreachable today

- File: `crates/sts2-content-cards-necrobinder/src/misery.rs`
- C#: `Misery.OnPlay`
  - `select (PowerModel)p.ClonePreservingMutability()` (snapshot of the target's debuffs), and for a new instance on
    another enemy `PowerModel power = (PowerModel)item.ClonePreservingMutability(); ... await PowerCmd.Apply(power, enemy, item.Amount, item.Applier, this);`
  - `PowerModel.DeepCloneFields()` is `_dynamicVars = DynamicVars.Clone(this); _internalData = InitInternalData();`
    after a `MemberwiseClone()`: the clone **keeps** the current `DynamicVars` values and all plain fields, and only
    resets `InitInternalData` state.
- Rust: the `None` arm of the `match` in `on_play`:
  `let power = PowerCmd::new_instance(cx.g, item.id, enemy);` then only `applier`, `target`,
  `skip_next_duration_tick`, `amount_on_turn_start` are copied; `data`, `card`, `cards` start empty.
  The engine keeps per-instance var deltas and plain fields in `data` too, so they are dropped.
- Concrete case: `SlowPower` (Debuff, keeps `DynamicVars["SlowAmount"]`, ported as `data[SLOW_AMOUNT]`). Play three
  cards, then Misery on a creature with Slow while a second enemy is alive. C#: the second enemy receives a Slow
  whose `SlowAmount` is already 3 (4 after Misery's own `AfterCardPlayed`), so the next powered attack on it this
  turn is multiplied by 1.4. Rust: the copy starts at 0 (1 after Misery), multiplier 1.1.
- Why LOW: the only source of `SlowPower` is `BygoneEffigy`, which fights alone (`BygoneEffigyElite`), so there is
  never a second enemy to copy to. I checked every C# power with `PowerType.Debuff` for instance state: the others
  with plain fields or var deltas (`ConfusedPower`, `ChainsOfBindingPower`, `DampenPower`, `TenderPower`,
  `SlothPower`, `SurroundedPower`) are player-side debuffs; `StranglePower` / `OblivionPower` keep their state in
  `InitInternalData`, which the C# clone resets as well; the `Temporary*Power` field is overwritten by
  `IgnoreNextInstance()` in both versions. So today the port and the C# agree for every reachable debuff.
- Same root cause, also unreachable: the C# clone still has `_amount == item.Amount` while
  `Hook.BeforePowerAmountChanged` and `power.BeforeApplied` run; the Rust instance has amount 0 until applied. No
  ported hook reads the amount of the power being applied at that point.

### LOW-2. `Spur`: heal silently skipped where the C# would throw — CERTAIN, unreachable today

- File: `crates/sts2-content-cards-necrobinder/src/spur.rs`
- C#: `await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this); await CreatureCmd.Heal(Owner.Osty, DynamicVars.Heal.BaseValue);`
- Rust: `if let Some(osty) = cx.osty() { CreatureCmd::heal(cx, osty, ...)?; }`
- Differs only if `Hook.ModifySummonAmount` reduces the summon to 0 **and** no Osty creature has ever existed in the
  combat: C# dereferences null inside `Heal`, Rust does nothing. No model in v0.107.1 reduces a summon to 0. Every
  other path (Osty alive, Osty dead-but-present, fresh summon) matches, including healing a dead Osty when the
  summon was reduced to 0 (`Owner.Osty` returns the dead creature in both).

---

## Files reviewed with no finding

Cards (`crates/sts2-content-cards-necrobinder/src/`): afterlife, banshees_cry, blight_strike, bodyguard, bone_shards,
borrowed_time, bury, calcify, call_of_the_void, capture_spirit, cleanse, countdown, danse_macabre, death_march,
deathbringer, deaths_door, debilitate, defend_necrobinder, defile, defy, delay, demesne, devour_life, dirge,
drain_power, dredge, eidolon, end_of_days, enfeebling_touch, eradicate, fear, fetch, flatten, forbidden_grimoire,
friendship, glimpse_beyond, grave_warden, graveblast, hang, haunt, high_five, invoke, legion_of_bone, lethality,
melancholy, necro_mastery, negative_pulse, neurosurge, no_escape, oblivion, pagestorm, parse, poke, protector,
pull_aggro, pull_from_below, putrefy, rattle, reanimate, reap, reaper_form, reave, right_hand_hand, sacrifice,
scourge, sculpting_strike, seance, sentry_mode, severance, shared_fate, shroud, sic_em, sleight_of_flesh, snap,
soul_storm, sow, spirit_of_ash, squeeze, strike_necrobinder, the_scythe, times_up, transfigure, undeath, unleash,
veilpiercer, wisp. (`misery`, `spur`: LOW findings above only.)

Potions (`crates/sts2-content-misc/src/potions/`): bone_brew, pot_of_ghouls, potion_of_doom.

Monster: `crates/sts2-content-monsters/src/monsters/osty.rs`.

Powers (`crates/sts2-content-powers/src/`): borrowed_time_power, calcify_power, call_of_the_void_power,
countdown_power, danse_macabre_power, debilitate_power, demesne_power, devour_life_power, doom_power,
enfeebling_touch_power, forbidden_grimoire_power, friendship_power, hang_power, haunt_power, lethality_power,
necro_mastery_power, neurosurge_power, oblivion_power, pagestorm_power, reaper_form_power, reattach_power,
sentry_mode_power, shroud_power, sic_em_power, sleight_of_flesh_power, spirit_of_ash_power,
summon_next_turn_power, veilpiercer_power.

Relics (`crates/sts2-content-relics/src/`): big_hat, bone_flute, book_repair_knife, bookmark, bound_phylactery,
funerary_mask, ivory_tile, undying_sigil.

Things specifically checked and found equal:

- Hook placement: every overridden hook sits inside `hooks! { }`; the functions outside it (`is_playable`,
  `calc_multiplier`, `after_created`, `after_downgraded`, `should_power_be_removed_after_owner_death`,
  `should_owner_death_trigger_fatal`) are behaviour-trait methods, as the brief requires. Every hook listed in a
  header's "Hooks overridden in C#" has a Rust counterpart; the only dropped override bodies are presentation.
- Osty attacks: all 13 `FromOsty` cards guard with `IsOstyMissing`, pass the Osty creature as attacker and the card
  as model source; `Calcify`, `ReaperForm`, `SicEm`, `BoneFlute`, `NecroMastery` test "dealer is Osty and its pet
  owner is my owner" as in C#. `Protector` / `Unleash` / `Squeeze` use the calculated var with the `ExtraDamage`
  term; `Sacrifice` computes block before the kill.
- Order of effects where it is observable: `BoneShards` (attack, block, kill), `Sacrifice` (calculate, kill, block),
  `SicEm` (attack then power, power applied even without Osty), `Snap` / `SculptingStrike` (choice after the attack,
  filter `Keywords` vs local keywords), `Fetch` (draw only if not yet finished this turn), `Dirge` (X summons, then
  X Souls, upgraded if the card is), `Severance` (draw-random, discard, hand), `EndOfDays` (apply to each, then one
  `DoomKill` over the re-evaluated hittable list), `Deathbringer` (hittable list re-evaluated for Weak).
- RNG: `Countdown` / `Haunt` (`CombatTargets.NextItem`, no draw on an empty list; Haunt guarded by count),
  `DrainPower` (`CombatCardSelection` whole-list shuffle then take n, after the attack), `Bookmark`
  (`CombatCardSelection.NextItem`), `BigHat` (one `GetDistinctForCombat` of n), `CallOfTheVoidPower` (one
  `GetDistinctForCombat(.., 1)` per card), Soul insertions at `CardPilePosition.Random`.
- Selection prompts: `Cleanse` (draw pile, exhaust, 1), `Dredge` (discard, exactly `min(Cards, 10 - hand)`),
  `Graveblast` (discard, 1), `Seance` (draw pile, transform, Cards), `Transfigure` / `Snap` / `SculptingStrike`
  (hand, 1) all use `min == max == n`, not cancelable, same filters.
- Per-instance state: `TheScythe` (`IncreasedDamage` in `state[0]`, written through to `deck_version`, recomputed in
  `after_downgraded`, copied by clone), `OblivionPower` (`cards` as the dictionary, duplicate add panics like the C#
  throws), `ReattachPower` (`IS_REVIVING`), cost modifiers of `BansheesCry` / `Melancholy` / `Flatten`.
- Doom: threshold `CurrentHp <= Amount`; kill only from the first doomed creature's power for the whole side, guarded
  by `IsOverOrEnding`, participants and `!IsDead`; `AfterDiedToDoom` fired once with the full list.

---

## Verdicts on the porter's "unsure" items (`port/notes/necrobinder.md`)

| Item | Verdict |
|---|---|
| `Misery` power clones | Right for every debuff that can reach the copy path today; the stated gap is real but unreachable (LOW-1). |
| `player == Owner.Player` in powers as `creature(me.owner).is_player` | Right. A pet's `Owner.Player` is null in C#, and `is_player` is false for Osty, so both skip. |
| `card.Owner.Creature == Owner` as `player_creature() == me.owner` | Right. |
| `Creature.PetOwner?.Creature` as `is_pet -> player`; `Monster is Osty` as `monster_id() == Osty` | Right (`Game::pet_owner_creature`). |
| `OblivionPower` dictionary in `PowerInst::cards`, duplicate `Add` panics; `Applier?.Player == null` | Right. |
| `ForbiddenGrimoirePower` extra reward, no-op in a sandbox combat | Right; now goes through `run::add_extra_reward` (the note about writing run state directly is stale). |
| `ReattachPower.AfterDeath` looking up `"DEAD_MOVE"` | Right. The segment graphs now define `DEAD_MOVE` (`helpers_monsters_hive.rs`), so the "skipped while stubs" fallback is dead code; `SetMoveImmediate(state)` without force matches. |
| `TheScythe`: `CurrentDamage` folded into the `Damage` var | Right. The table now has base 13, so `after_created` is redundant but harmless (note and core request 7 are stale). |
| `Spur` skips the heal when no Osty exists | Acceptable; differs only where the C# would crash (LOW-2). |
| `Hang`: overflow test in `i64` | Right (C# `int` sum cannot overflow at the clamp of 999,999,999 either). |
| `BoneFlute`: block passed as amount + `UNPOWERED` | Right: `GainBlock(creature, BlockVar, null)` forwards `BaseValue` and `Props`. |
| `CaptureSpirit`: `Damage(ctx, target, DamageVar, this)` with the var's props and the player as dealer | Right: that overload resolves to `cardSource.Owner.Creature` as dealer and the card as source. |
| `DrainPower`: `TakeRandom` shuffles the whole filtered list | Right. `TakeRandom` is not an iterator method, so the `ToList().UnstableShuffle(rng)` runs at the call (after the attack); the `LAZY` remark is harmless. |
| `CallOfTheVoidPower`: one `GetDistinctForCombat(.., 1).First()` per card | Right, including applying Ethereal before the batch add. |
| `GlimpseBeyond` / `LegionOfBone` ported literally | Fine; both are `MultiplayerOnly` in the table and cannot appear. |
| `Lethality`: count of attack plays started this turn, owner check dropped | Right, including the `CurrentPlayIndex > 0` and "card in Play pile counts itself" branches. |
| "Until `DieForYouPower` is ported a dead Osty is dropped from the pet list" | Stale: `DieForYouPower` is ported, so a dead Osty stays in `pets` and `Game::osty()` returns it, as `Player.Osty` does. |
| Duplicated `DoomKill` / `do_reattach` bodies | Stale: both now live once in `sts2_core::shared::{doom, reattach}` and match the C#. |
| C# oddities kept (`BoneShards` no block without Osty, `SicEm` power without Osty, `Snap` / `SculptingStrike` choice regardless, `RightHandHand` reads `Resources.EnergyValue`, Doom first-creature rule, `Fetch` per-instance check) | All confirmed present in the C# and reproduced. |

## Not reviewed

- Generated-table values for content outside this package (e.g. `Soul`, `SweepingGaze`, `DieForYouPower`), and the
  engine's hook dispatch order / turn-flow participant lists, were read only as far as needed to interpret this
  package's code; they were not audited.
