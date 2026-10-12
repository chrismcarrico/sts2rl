# Porting brief

You are porting Slay the Spire 2 (v0.107.1) content classes from decompiled C# to Rust. The
engine (`crates/sts2-core`) already exists and mirrors the C# API closely. Your job is to fill
in the stub files of **one package** so that each class behaves exactly as the C# does.

The goal is **seed-exact fidelity**: same RNG calls in the same order, same hook order, same
arithmetic. A port that is "equivalent in spirit" but draws one random number differently is wrong.

## Your files

- Run `cargo xtask status <pkg>` to list your package's files and their status.
- You may edit only:
  - your package's content files (listed by the command above),
  - `crates/*/src/helpers_<pkg>.rs` (helpers shared by your classes; one per crate you own files in),
  - `crates/sts2/tests/pkg_<pkg>.rs` (your tests),
  - `port/notes/<pkg>.md` and `port/core_requests/<pkg>.md`.
- Never edit `sts2-core`, generated files (`gen/`, any `lib.rs`), `Cargo.toml`, tools, or another package's files.
  If the engine lacks something you need, see "When the engine is missing something".

Each stub has the C# source in comments at the top, then a Rust skeleton. Replace the skeleton,
keep the C# header, and change line 1 to `// PORT-STATUS: done`.

## What a ported file looks like

```rust
// PORT-STATUS: done
//! `Bash` (card). C# source: ...
// ...C# stays here...
#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bash;

impl Hooks<CardUid> for Bash {}          // no hook overrides

impl CardBehavior for Bash {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        PowerCmd::apply(cx, PowerId::VulnerablePower, target, cx.card(me).var(Var::VulnerablePower), Some(cx.player_creature()), Some(me))?;
        Ok(())
    }
}
```

A class with hook overrides uses the `hooks!` macro (it records which hooks are implemented;
a hook written outside `hooks!` is never called):

```rust
hooks! { impl Hooks<PowerRef> for StrengthPower {
    fn modify_damage_additive(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec,
                              props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if Some(me.owner) != dealer { return Dec::ZERO; }
        if !props.is_powered_attack() { return Dec::ZERO; }
        Dec::from_i32(g.power(me).amount)
    }
}}
impl PowerBehavior for StrengthPower {}
```

Read these finished files before starting; they cover most patterns:

| Pattern | File |
|---|---|
| Attack + apply power | `sts2-content-cards-ironclad/src/bash.rs` |
| Block, draw | `shrug_it_off.rs`, `pommel_strike.rs` |
| Player choice (hand / pile / upgrade) | `true_grit.rs`, `headbutt.rs`, `armaments.rs`, `burning_pact.rs` |
| X-cost, hit count, all enemies | `whirlwind.rs` |
| Clone a card, generated card | `anger.rs` |
| Auto-play | `havoc.rs` |
| Power: damage/block modifiers, turn-end tick | `sts2-content-powers/src/{strength,vulnerable,weak,frail,dexterity}_power.rs` |
| Power: `Should*` hook, remove itself | `no_draw_power.rs` |
| Relic: hook with a choice | `sts2-content-relics/src/gambling_chip.rs`, `burning_blood.rs` |
| Monster: move graph, ascension values, instance fields | `sts2-content-monsters/src/monsters/nibbit.rs` |
| Encounter | `encounters/nibbits_weak.rs`, `nibbits_normal.rs` |
| Tests | `crates/sts2/tests/choices.rs`, `tests/common/mod.rs` |

The hook signatures are in `crates/sts2-core/src/hooks.rs` (`define_hooks!`), behaviour traits in
`registry.rs`, commands in `cmd/*.rs`, card helpers in `card.rs`, queries in `query.rs`.
**Read those files**; they are the API reference. Each Rust function names the C# member it ports.

## Translation rules

### Mechanical mapping

| C# | Rust |
|---|---|
| `await X(...)` | `x(...)?` (effects return `R`; end with `Ok(())`) |
| `PlayerChoiceContext choiceContext` parameter/argument | dropped |
| `new ThrowingPlayerChoiceContext()` / `BlockingPlayerChoiceContext` | dropped |
| `Owner.Creature` (card/relic/potion owner) | `cx.player_creature()` |
| `Owner` (a power's owner creature) | `me.owner` |
| `Creature` (in a monster) | `me` |
| `player == Owner` / `card.Owner == Owner` (player identity checks) | always true in single player: drop the check, **keep** any creature comparison |
| `DynamicVars.Damage.BaseValue` | `cx.card(me).var(Var::Damage)` (a `Dec`) |
| `DynamicVars.Cards.IntValue` | `cx.card(me).var_int(Var::Cards)` |
| `DynamicVars["Name"].BaseValue` | `.var(Var::Name)` |
| `DynamicVars.X.BaseValue += n` (card) | `cx.card_mut(me).add_var(Var::X, n)` |
| relic / power / potion vars | `cx.relic_var(RelicId::X, Var::Y)`, `cx.power_var(PowerId::X, Var::Y)`, `cx.potion_var(PotionId::X, Var::Y)` |
| `Amount` (power) | `cx.power(me).amount` |
| `IsUpgraded` | `cx.card(me).is_upgraded()` |
| `ModelDb.Card<T>()` / `Power<T>` / ... | `CardId::T`, `PowerId::TPower`, ... (enum variants are the C# class names) |
| `PowerCmd.Apply<T>(ctx, target, amount, applier, card)` | `PowerCmd::apply(cx, PowerId::T, target, amount, applier, card)?` |
| `PowerCmd.Apply<T>(ctx, targets, ...)` (IEnumerable) | `PowerCmd::apply_all(cx, PowerId::T, &targets, ...)?` |
| `creature.HasPower<T>()` / `GetPower<T>()` / `GetPowerAmount<T>()` | `cx.has_power(c, id)` / `cx.get_power(c, id)` / `cx.power_amount(c, id)` |
| `DamageCmd.Attack(x).FromCard(this).Targeting(t).Execute(ctx)` | `DamageCmd::attack(x).from_card(me).targeting(cx.g, t).execute(cx)?` |
| `.TargetingAllOpponents(CombatState)` | `.targeting_all_opponents(cx.g)` |
| `.TargetingRandomOpponents(CombatState[, false])` | `.targeting_random_opponents(true /*allowDuplicates*/)` |
| `.FromMonster(this)` | `.from_monster(me)` (targets all opponents, as in C#) |
| `.FromOsty(osty, this)` | `.from_osty(osty, me)` |
| `DamageCmd.Attack(DynamicVars.CalculatedDamage)` | `DamageCmd::attack_calculated(me, Var::CalculatedDamage)` + `calc_multiplier` (below) |
| `attackCommand.Results` | the `AttackCommand` returned by `execute` (`.results`, `.all_results()`) |
| `CreatureCmd.Damage(ctx, target, amount, props, dealer, card)` | `CreatureCmd::damage_one(cx, target, amount, props, dealer, card)?` (`damage` for a list) |
| `CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay)` | `CreatureCmd::gain_block_var(cx, cx.player_creature(), me, Var::Block, Some(play))?` |
| `CreatureCmd.GainBlock(c, amount, props, cardPlay)` | `CreatureCmd::gain_block(cx, c, amount, props, play)?` |
| `CardPileCmd.Draw(ctx, n, Owner)` | `CardPileCmd::draw(cx, n, false)?` |
| `CardPileCmd.Add(card, PileType.X[, position])` | `CardPileCmd::add_to(cx, card, PileType::X)?` / `CardPileCmd::add(cx, card, pile, position, None)?` |
| `CombatState.CreateCard<T>(Owner)` | `combat::create_card(cx.g, CardId::T)` |
| `CardPileCmd.AddGeneratedCardToCombat(card, pile, Owner[, pos])` | `CardPileCmd::add_generated_card_to_combat(cx, card, pile, true, CardPilePosition::Bottom)?` (`true` = creator is the player; pass `false` when C# passes `null`) |
| `CardPileCmd.AddToCombatAndPreview<T>(targets, pile, n, creator)` | `CardPileCmd::add_to_combat_and_preview(cx, CardId::T, pile, n, by_player, CardPilePosition::Bottom)?` |
| `PileType.Hand.GetPile(Owner).Cards` | `cx.combat().hand.clone()` (also `.draw`, `.discard`, `.exhaust`, `.play`; index 0 is the top) |
| `card.Keywords.Contains(CardKeyword.X)` | `card::has_keyword(cx.g, c, Keywords::X)` |
| `card.EnergyCost.AddThisTurn(n)` etc. | `cx.card_mut(c).cost.add_this_turn(n)` (see `card.rs` `impl EnergyCost`) |
| `card.SetToFreeThisTurn()` | `cx.card_mut(c).set_to_free_this_turn()` |
| `ResolveEnergyXValue()` | `card::resolve_energy_x_value(cx.g, me)` |
| `CreateClone()` / `CreateDupe()` | `card::create_clone(cx.g, me)` / `card::create_dupe(cx.g, me)` |
| `Owner.RunState.Rng.CombatTargets.NextItem(list)` | `cx.rng(Stream::CombatTargets).next_item(&list)` (collect `list` into a `Vec` first) |
| `CombatState.HittableEnemies` | `cx.hittable_enemies()` |
| `CombatState.GetOpponentsOf(c)` / `GetTeammatesOf(c)` / `Enemies` | `cx.opponents_of(c)` / `cx.teammates_of(c)` / `cx.enemies()` |
| `c.IsAlive` / `IsDead` / `CurrentHp` / `MaxHp` / `Block` | `cx.is_alive(c)` / `cx.is_dead(c)` / `cx.creature(c).hp` / `.max_hp` / `.block` |
| `AscensionHelper.GetValueIfAscension(level, a, b)` | `const X: AscValue = AscValue::new(Ascension::Level, a, b);` then `cx.asc(X)` |
| `CombatManager.Instance.IsInProgress` / `IsEnding` / `IsOverOrEnding` | `hook::in_progress(cx.g)` / `hook::is_ending(cx.g)` / `hook::is_over_or_ending(cx.g)` |
| `CombatManager.Instance.History.CardPlaysFinished` | `cx.card_plays_finished()` yields `(entry, play)`; `entry.happened_this_turn(cx.g)` |
| `History.Entries.OfType<XEntry>()` | iterate `cx.history()` and match `HistoryKind::X { .. }` |
| `decimal` literal `1.5m` | `dec!(1.5)`; `Dec::from_i32(n)`, `Dec::ZERO`, `Dec::ONE` |
| `(int)someDecimal` | `d.trunc_i32()` (the only decimal-to-int conversion; never round) |
| `CardSelectCmd.FromHand(ctx, Owner, prefs, filter, this)` | `CardSelectCmd::from_hand(cx, prefs, filter, ModelRef::Card(me))?` |
| `new CardSelectorPrefs(CardSelectorPrefs.ExhaustSelectionPrompt, 1)` | `Prefs::exhaust(1)` (`discard`, `upgrade`, `transform`, `remove`, `enchant`; `Prefs::source(n)` for the class's own `SelectionScreenPrompt`; `Prefs::range(Prompt::X, min, max)`) |

Modify/Should hooks (`modify_*`, `try_modify_*`, `should_*`) receive `g: &Game` instead of
`cx: &mut Cx` and must not mutate. In C# these are the non-async overrides.
`TryModifyX(..., out v)` hooks return `Option<v>`: `Some(new)` where C# returns true.

### Strip presentation, keep logic

Delete: `CreatureCmd.TriggerAnim`, `Cmd.Wait`, `Cmd.CustomScaledWait`, `VfxCmd`, `SfxCmd`,
`TalkCmd`, `ThinkCmd`, anything on `N*` nodes (`NCombatRoom`, `NPowerUpVfx`, ...), `Flash()`,
`Status = RelicStatus...`, `InvokeDisplayAmountChanged`, `DisplayAmount`, `ShowCounter`, hover tips,
asset paths, animators, `.WithHitFx/.WithAttackerAnim/.WithAttackerFx/.OnlyPlayAnimOnce`,
`TaskHelper.RunSafely(<visuals>)`, achievements, `CardCmd.Preview*`, anything using `Rng.Chaotic`,
`ShouldGlowGold/Red`, `OnEnqueuePlayVfx`.

Keep any field that gameplay code reads, even if it also drives a counter display. When unsure
whether something is presentation, keep it and say so in your notes.

`TestMode.IsOn/IsOff` branches: use the **non-test** (`TestMode.IsOff`) behaviour unless
`port/testmode_decisions.md` lists the class. If the two branches differ in gameplay and the class
is not listed, leave `// BLOCKED(core): TestMode decision needed` and note it.

### Keep literally

- Statement order, early returns, and every guard (`IsDead`, `IsAlive`, `IsOverOrEnding`, null checks).
- `.ToList()` copies taken before mutation: iterate over a snapshot `Vec`, not the live pile.
- Apparent bugs and odd edge cases. Do not "fix" the game.
- Lazy LINQ: if an un-materialised `IEnumerable` is evaluated after a mutation in C#, evaluate it at
  that later point in Rust too. Mark such spots `// LAZY:`.

### RNG

- Same stream, same method, same arguments, same number of calls, in the same order - including
  draws whose result is unused and draws inside conditions.
- `NextItem(emptyList)` draws nothing and returns null; `NextItem` on a one-element list still draws.
  `rng.next_item(&v)` reproduces both.
- Never replace `list.UnstableShuffle(rng).Take(n)` with n picks, or vice versa. Use
  `cx.rng(stream).shuffle(&mut v)` for `UnstableShuffle`/`Rng.Shuffle`; `CardPileCmd::stable_shuffle_cards` for `StableShuffle` of cards.
- Streams: `Stream::{Shuffle, CombatCardGeneration, CombatPotionGeneration, CombatCardSelection, CombatEnergyCosts, CombatTargets, MonsterAi, Niche, CombatOrbs}`
  (`Rng.CombatOrbGeneration` is `Stream::CombatOrbs`); player streams `cx.player_rng(PStream::{Rewards, Shops, Transformations})`.
- Random card generation: `CardFactory::get_distinct_for_combat(cx.g, &cards, n, stream)` and
  `get_for_combat`; `Owner.Character.CardPool.GetUnlockedCards(...)` is `CardFactory::character_cards(cx.g)`.
  Keep `.Where(...)` filters applied to the pool in the same order.

### Numbers

- `decimal` -> `Dec`. Truncate with `.trunc_i32()` only where the C# casts to `int`.
- `float` -> `f32`, `double` -> `f64`, never the other way round. `int` -> `i32`.
- Collections: use `Vec`. Do not iterate a `HashMap`/`HashSet` (the gate rejects them).

### Per-instance state

Instances are plain data with a few scratch slots. Name each slot with a constant at the top of
the file, mirroring the C# field:

```rust
/// `_attacksPlayedThisTurn`
const ATTACKS: usize = 0;
cx.relic_mut(me).unwrap().state[ATTACKS] += 1;
```

| Kind | Slots |
|---|---|
| Card | `cx.card_mut(me).state: [i32; 4]` (copied when the card is cloned, like C# fields), plus `.dec_state: Dec` for one `decimal` field that can be fractional |
| Power | `cx.power_mut(me).data: [i32; 4]`, `.card: Option<CardUid>` for a remembered card, `.cards: Vec<(CardUid, i32)>` for a `Dictionary<CardModel,int>`/`HashSet<CardModel>` in insertion order |
| Relic | `cx.relic_mut(me).unwrap().state: [i32; 6]` (persists across combats, like `[SavedProperty]`) |
| Monster | `cx.monster_mut(me).state: [i32; 8]`; slots 0 and 1 are also what `Spawn::with(i, v)` sets from an encounter |
| Enchantment | `cx.card_mut(c).enchant.as_mut().unwrap().state: [i32; 2]` |

Booleans are 0/1. A creature handle fits in a slot as `c.0 as i32`. If a class needs more or
richer state than this, file a core request.

**Per-instance `DynamicVars` of a power** (`DynamicVars["X"].BaseValue++` on a power instance):
keep the *delta* in a `data` slot and read `PowerId::X.def()` base + delta.

**Calling a method of another class** (`power.IncrementSelfDamage()`, `girya.TimesLifted++`): you may
read *and write* another class's documented slot directly when the C# calls a public member of that
class; add a comment naming the C# member. Do not call into another content crate.

For a card whose combat copy writes through to its deck copy (`DeckVersion`), use
`cx.card(me).deck_version` (an `Option<CardUid>`).

### Cards

- Cost, type, rarity, target, keywords, tags, vars and **`OnUpgrade` are table-driven**. Do not port
  `OnUpgrade`, `CanonicalVars`, `CanonicalKeywords`, the constructor, or `GainsBlock`. If a card's
  `OnUpgrade` does something other than change vars/cost/keywords, implement `on_upgrade`.
- `CalculatedVar` / `CalculatedDamageVar` / `CalculatedBlockVar`: implement
  `fn calc_multiplier(&self, g, me, key, target) -> Dec` with the body of the `WithMultiplier` lambda;
  read the result with `vars::calculate(cx.g, me, Var::CalculatedHits, target)`.
- Dynamic `TargetType`, `IsPlayable`, `HasTurnEndInHandEffect`, `OnTurnEndInHand`, `AfterCreated`,
  `AfterDowngraded`: there is a `CardBehavior` method for each.
- Multiplayer-only cards (the header's `MultiplayerConstraint`): mark done with an empty impl and a
  one-line comment; they cannot appear in single player.

### Powers

- `Type`, `StackType`, `InstanceType`, `AllowNegative` are table-driven.
- `BeforeApplied`, `AfterApplied`, `AfterRemoved`, `ShouldPowerBeRemovedAfterOwnerDeath`,
  `ShouldOwnerDeathTriggerFatal` are `PowerBehavior` methods (not hooks).
- `InitInternalData()` fields go in `data` slots.
- Subclasses of `TemporaryStrengthPower` / `TemporaryDexterityPower` / `TemporaryFocusPower` are
  already ported (`temporary_power!`). `ITemporaryPower.IgnoreNextInstance()` is
  `shared::temporary::ignore_next_instance(cx.g, power_ref)`.
- When a C# class calls a *method defined on another content class* (e.g. `VulnerablePower`
  calling `PaperPhrog.ModifyVulnerableMultiplier`), that method must live in `sts2_core::shared`,
  because content crates do not depend on each other. Check `crates/sts2-core/src/shared/` first;
  if it is not there, file a core request. Reading another class's *data* (power amount, relic
  presence, card id) is fine and needs no request.

### Monsters

- HP is table-driven. Port move damage numbers as `AscValue` constants.
- `GenerateMoveStateMachine()` becomes `fn graph(...)` using `graph!(|b| { ... })`; keep the same
  states, ids, follow-ups, branch weights and repeat rules. See `monster.rs` `GraphBuilder`.
  If the C# builds different graphs depending on instance fields, return different `graph!`s (see Nibbit).
- Intents: `Intent::SingleAttack(X.into())`, `MultiAttack(dmg.into(), hits.into())`, `Buff`, `Debuff`, `Defend`, ...
- Move bodies are `fn name(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R`.
- Summons: `CreatureCmd::add(cx, MonsterId::X, Some("slot"))?`. Drop `CombatState.IsLiveCombat()` checks (always true).
- `SetMoveImmediate(state)`: `monster::set_move_immediate_by_id(cx.g, me, "STATE_ID", false)`.
- Custom stun moves (`CreatureCmd.Stun(c, SomeMove, next)`): register the move in your
  `helpers_<pkg>.rs` `register()` with `r.stun_move("Class.MoveName", f)` and call
  `monster::stun_internal_with(cx.g, c, Some("Class.MoveName"), next)`.

### Encounters

`generate_monsters` returns `Vec<Spawn>` in the same order as C#. Use the `rng` argument where C#
uses the encounter's `Rng`. Fields the encounter sets on a monster go through `Spawn::with(slot, value)`
using constants exported by the monster's file.

### Potions

```rust
impl Hooks<PotionRef> for X {}          // or hooks! { ... } if the potion overrides hooks
impl PotionBehavior for X {
    fn on_use(&self, cx: &mut Cx, me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R { ... }
}
```

`me` has already left its slot but is the right `source: this` (`ModelRef::Potion(me)`).
`AssertValidForTargetedPotion(target)` -> `target.expect("target")`. Test with `spec.potions` /
`add_potion_silently` and `Action::UsePotion { slot, target }` (`Some(CreatureId::PLAYER)` for
`Self`/`AnyPlayer` potions).

### More mappings (found by the pilot)

| C# | Rust |
|---|---|
| `CreatureCmd.Damage(ctx, target, amount, props, this)` in a card | `CreatureCmd::damage_one(cx, t, amt, props, Some(cx.player_creature()), Some(me))` (dealer is the card's owner) |
| `DynamicVars.Strength` / `.Vulnerable` / `.Weak` / `["Power"]` | `Var::StrengthPower` / `Var::VulnerablePower` / `Var::WeakPower` / `Var::Power`; `PowerVar<T>("Name")` -> `Var::Name` |
| in a power: `player == Owner.Player`, `card.Owner.Creature == Owner` | `cx.creature(me.owner).is_player`, `cx.player_creature() == me.owner` (keep the check in powers: monsters can own powers) |
| `PlayerCombatState.AllCards` | iterate `ALL_PILES` (not `Combat::all_cards`) |
| `PlayerCmd.GainEnergy(x, Owner)` | `PlayerCmd::gain_energy(cx, Dec)` |
| `CardPileCmd.Draw(ctx, Owner)` | `CardPileCmd::draw_one(cx)?` |
| `CardCmd.AutoPlay(ctx, card, null)` | `CardCmd::auto_play(cx, c, None, AutoPlayType::Default, false)` |
| `CardCmd.Exhaust(ctx, c)` | `CardCmd::exhaust(cx, c, false)` |
| `CardCmd.Upgrade(c)` / `Upgrade(cards, style)` | `CardCmd::upgrade(cx.g, c)` / `CardCmd::upgrade_many(cx.g, &cards)` (take `&mut Game`) |
| `CardCmd.Transform(a, b)` | `CardCmd::transform(cx, a, b)` |
| `Hook.ModifyDamage(run, combat, target, dealer, dmg, props, card, All, None, out _)` | `hook::modify_damage(cx.g, target, dealer, dmg, props, card, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0` |
| `DynamicVars.ContainsKey("X")` | `cx.card(c).var_index(Var::X).is_some()` |
| `p.ShouldOwnerDeathTriggerFatal()` | `power_b(id).should_owner_death_trigger_fatal(g, p)` |
| `CombatState.CurrentSide`, `c.Side`, `room is CombatRoom`, `power.Applier` | `cx.combat().side`, `cx.creature(c).side`, `room.is_combat`, `cx.power(me).applier` |
| relic state in a query hook | `g.relic(me).unwrap().state[..]` |
| `History.Entries.OfType<DamageReceivedEntry>()` | match `HistoryKind::DamageReceived { result, .. }`; `e.Actor` -> `e.actor`; `CardPlaysStarted` -> `g.card_plays_started()` |
| `BlockGainedEntry.CardPlay != cardPlay` | compare `HistoryKind::BlockGained { play, .. }` with `cardPlay.map(|p| p.serial)` |
| `creature.HpDisplay.IsInfinite()` / `HpDisplay = X` | `cx.creature(c).hp_display.is_infinite()` / `cx.creature_mut(c).hp_display = HpDisplay::X` |
| `Rng.NextItem(HittableEnemies)` | bind the list first: `let e = cx.hittable_enemies(); cx.rng(S).next_item(&e)` |
| `GetWithModifiers(CostModifiers.Local)`, `CostsX`, `EnergyCost.SetThisCombat(0)` | `card::cost_with_modifiers(g, c, true, false)`, `cost.costs_x`, `cost.set_this_combat(0, false)` |
| `CanonicalStarCost`, `HasStarCostX`, `ResolveStarXValue()` | `def().star_cost`, `def().star_x`, `card::resolve_star_x_value` |
| `Monster.IntendsToAttack` | `monster::intends_to_attack` |
| `CardCmd.Discard(ctx, cards)`, `CardPileCmd.Shuffle`, `CardSelectCmd.FromHandForDiscard` | `CardCmd::discard_many`, `CardPileCmd::shuffle`, `CardSelectCmd::from_hand_for_discard` |
| `CardCmd.Enchant<T>`, `ApplyKeyword`, `ApplySingleTurnSly`, `ClearAffliction`, `GiveSingleTurnRetain()` | `CardCmd::enchant(g, id, c, amt)`, same names in `cmd/card.rs`, `single_turn_retain = true` |
| `CardCmd.TransformTo<T>(card)` | `combat::create_card` (or `run::create_card` out of combat) + `CardCmd::transform` |
| `PowerCmd.Remove<T>(c)`, `PowerCmd.Decrement(p)` | `PowerCmd::remove_by_id`, `PowerCmd::decrement` |
| `PlayerCombatState.TurnNumber`, `e.HappenedLastPlayerTurn(..)` | `cx.combat().turn_number`, `entry.happened_last_player_turn(g)` |
| `PlayerCmd.EndTurn(Owner, canBackOut: false)` | `PlayerCmd::end_turn(cx)` (the turn ends after the current action) |
| `override GetResultPileTypeForCardPlay()` | `fn result_pile_type_for_card_play(&self, g, me, base) -> PileType` on `CardBehavior` |
| `combatRoom.AddExtraReward(player, reward)` | `run::add_extra_reward(cx.g, Reward::gold(40))` (no-op in a sandbox) |
| `ModelDb.CardPool<X>().GetUnlockedCards(..)` | `CardFactory::unlocked_cards(CardPoolId::X)` |
| `Owner.Pets.Contains(c)` | pets exist only for the player: `g.creature(owner).is_player && g.combat().pets.contains(&c)` |
| `DisplayAmount` (powers and relics with a counter) | `fn display_amount(..)` on the behaviour trait (an `Option` for relics: `None` when `ShowCounter` is false) |
| static factory on another class built only from commands (`Shiv.CreateInHand`) | `sts2_core::shared` (`shared::shiv::create_in_hand`, `shared::soul::create`, ...); if it is missing there, file a core request rather than copying it into `helpers_<pkg>.rs` |

Orbs (`orbs.rs`): `OrbCmd::{channel, evoke_next, evoke_last, passive, add_slots, remove_slots, get_random_orb}`,
`hook::modify_orb_value`, `cx.orb(r)` / `cx.orb_mut(r)` (`OrbInst::value`, `initial_value`),
`cx.combat().orbs` / `.orb_capacity`; an orb class implements `OrbBehavior` (`passive_val`, `evoke_val`, `passive`, `evoke`, turn triggers).

`ReattachPower.DoReattach()` -> `shared::reattach::do_reattach(cx, power_ref)`.

`SwipePower.Steal(card)` -> `shared::swipe::steal(cx, power_ref, card)`.
Encounter fields set by an event before combat (`encounter.Setting = x`) -> `event::enter_combat_with(cx, id, Some([..]), rewards, resume)`
(they arrive in `cx.combat().encounter_state`); fields read after it -> `cx.run().last_encounter_state`.
`MinGoldReward`/`MaxGoldReward` overrides -> `fn gold_reward_range` on `EncounterBehavior`.
`CreatureCmd.Add(preconfiguredMonster, ..)` -> `combat::create_creature`, set its `state` slots, then `CreatureCmd::add_created`.
`AddBranch(state, int, MoveRepeatType)` is a cooldown; `AddBranch(state, int)` is maxRepeats.
`Sim::with_cx` does not run the win check: tests that kill through it call `combat::check_win_condition`.

A wrong value in a generated table (`sts2-core/src/gen/`) is a core request like any other.
Test pitfalls: `AfterCardDrawn` fires for the opening hand; reward flows only run from a real
root action (`sim.step`), not inside `with_cx`; state set on `sim.g` while a choice is pending is
lost when the choice is answered (set it before the action that raises the choice).

`PowerCmd::apply` returns `R<Option<PowerRef>>`. `CardFactory::get_for_combat` /
`get_distinct_for_combat` / `add_generated_card(s)_to_combat` all exist; check `factory.rs`.

The full decompiled C# is at `.reference/src/<Namespace>/<Class>.cs` (repo root of your worktree;
`tools/cs <path-under-src>` prints it compactly). Read it whenever an engine member's exact
behaviour matters, and report any place where `sts2-core` disagrees with it.
`tools/setport.py <file> [status] < body.rs` replaces a stub's Rust body while keeping its C# header.

### Conventions for the unclear cases

- **Blocked classes**: port everything else, leave the partial behaviour live, keep
  `fn ported(&self) -> bool { false }`, and still test what works.
- **Dropped non-hook members** (presentation-only `AfterApplied`, VFX-only `Data` fields): a plain
  `// DROPPED: <member>: reason` comment.
- **Multiplayer-only classes** (cards with `MultiplayerOnly`, powers only they apply): port
  literally if it is cheap, otherwise an empty impl with `// DROPPED: multiplayer only`. One
  test asserting the card is not in the unlocked pool is enough.
- **Truncation**: damage/block stay `Dec` until the engine commits them (`trunc_i32` inside the
  commands). Do include a fractional case (e.g. Weak or Vulnerable) in tests for anything multiplicative.
- Every `fn <hook>` must sit **inside** the `hooks! { ... }` block, or it is never called.

### Events

An event is one straight-line function. `SetEventState(description, options)` followed by the
player's click becomes `event::choose_option(cx, page_key, &options)?`, which returns the index of
the chosen option; then run that option's handler inline. Worked examples:
`crates/sts2-content-events/src/{wellspring,dense_vegetation,neow}.rs`, tests in
`crates/sts2/tests/events_basic.rs`.

```rust
impl EventBehavior for Wellspring {
    fn calculate_vars(&self, cx: &mut Cx) -> R {                 // CanonicalVars + CalculateVars()
        event::set_var(cx.g, "BatheCurses", dec!(1));
        Ok(())
    }
    fn run(&self, cx: &mut Cx) -> R {                            // GenerateInitialOptions + handlers
        let options = [EventOption::new("WELLSPRING.pages.INITIAL.options.BOTTLE"), EventOption::new("WELLSPRING.pages.INITIAL.options.BATHE")];
        match event::choose_option(cx, "WELLSPRING.pages.INITIAL.description", &options)? {
            0 => { /* Bottle() */ event::finish(cx, "WELLSPRING.pages.BOTTLE.description") }
            _ => { /* Bathe() */  event::finish(cx, "WELLSPRING.pages.BATHE.description") }
        }
    }
}
```

| C# | Rust |
|---|---|
| `new EventOption(this, Handler, "KEY", ...)` | `EventOption::new("KEY")`; a `null` handler (locked option) -> `EventOption::locked("KEY")` (it is shown but cannot be picked; indices returned are into your full slice) |
| `RelicOption<T>(handler, page)` / `.WithRelic<T>()` | `event::relic_option(EventId::X, RelicId::T, "INITIAL")` / `.with_relic(RelicId::T)` |
| ancient `RelicOption<T>()` pages | build the `Vec<EventOption>` and call `event::choose_ancient_relic(cx, &options)?` (obtains the relic and finishes) |
| `SetEventFinished(L10NLookup("KEY"))` | `event::finish(cx, "KEY")` (then return) |
| `DynamicVars["X"]` / `.BaseValue = v` | `event::var(cx.g, "X")`, `event::var_int`, `event::set_var(cx.g, "X", v)`; declare every `CanonicalVars` entry in `calculate_vars` first, in order, then the `CalculateVars()` body |
| `Rng` (the event's own) | `event::with_rng(cx, |r| r.next_int_range(a, b))` |
| `Owner.PlayerRng.Rewards`, `Owner.RunState.Rng.Niche` ... | `cx.player_rng(PStream::Rewards)`, `cx.rng(Stream::Niche)` as usual |
| private fields of the event | `event::state_mut(cx.g).state: [i32; 8]` and `.cards: Vec<CardUid>` (name the slots) |
| `IsAllowed(runState)` | `fn is_allowed(&self, g: &Game) -> bool` (multiplayer-only conditions are always satisfied) |
| `EnterCombatWithoutExitingEvent<T>(rewards, resume)` | `return event::enter_combat(cx, EncounterId::T, rewards, resume);` then continue in `fn resume(&self, cx)` if `resume` is true |
| `RewardsCmd.OfferCustom(Owner, list)` | `rewards::offer_custom(cx, vec![Reward::potion(p), Reward::gold(50), Reward::relic(r), Reward::cards(options, 3)])?` |
| `new CardReward(CardCreationOptions.ForNonCombatWithDefaultOdds(pools, filter), n, Owner)` | `Reward::cards(CardCreationOptions::for_non_combat_with_default_odds(pools, CardFilter::None), n)` |
| `CardFactory.CreateForReward(Owner, n, options)` | `rewards::create_for_reward(cx, n, &options)?` |
| `RelicFactory.PullNextRelicFromFront(Owner)` (+ rarity) | `relic_bag::pull_next_relic_from_front(cx.g)` / `_rarity(cx.g, rarity)` |
| `PotionFactory.CreateRandomPotionOutOfCombat(Owner, rng)` | `run::with_rng(cx.g, RngSel::Player(PStream::Rewards), |g, r| relic_bag::create_random_potion_out_of_combat(g, r, &[]))` |
| `PlayerCmd.MimicRestSiteHeal(Owner)` | `rest::execute_rest_site_heal(cx, true)?` |
| `Owner.RunState.CreateCard(ModelDb.Card<T>(), Owner)` | `run::create_card(cx.g, CardId::T)` |
| `CardPileCmd.AddCursesToDeck(curses, Owner)` | `CardPileCmd::add_curses_to_deck(cx, &[CardId::T])?` |

Rules specific to events:

- Everything from the start of `run` replays whenever a later choice is answered, so `run` must be
  deterministic given the game state: no state outside `cx`, and take RNG draws exactly where the C# does
  (option generation draws happen before the first `choose_option`).
- `.ThatDoesDamage(..)`, `.ThatHasDynamicTitle()`, hover tips, dialogue, VFX/SFX, `Node`/layout members: drop.
- Multi-page events are nested `choose_option` calls (or a loop for "repeat until leave" events).
- Test events with `Sim::new_run(seed, character, asc)`, advance to the map, set up `sim.g` *before*
  entering, then `sim.debug_enter_event(EventId::X)` and step `Action::Select { idx }`
  (see `events_basic.rs`). Assert numbers from the C#.

Ancients and pre-configured relics: when the C# sets up a relic instance before offering it
(`relic.SetupForPlayer(Owner)`, `seaGlass.CharacterId = ..`), compute the relic's initial slots in
the event and offer it with `event::relic_option(..).with_relic_state([..; 6])`;
`event::choose_ancient_relic` (or `RelicCmd::obtain_with_state(cx, id, state)`) then obtains it with
those slots. Slot layouts that more than one crate needs live in `sts2_core::shared::relics`
(`dusty_tome::{ANCIENT_CARD, setup_for_player, state_for}`, `sea_glass::{CHARACTER_ID, state_for}`,
`touch_of_orobas::{STARTER_RELIC, UPGRADED_RELIC, setup_for_player}`): the relic's file and the event both use
those, since the events crate cannot import the relics crate.
Other helpers: `rewards::offer_custom_unskippable`, `rewards::wax_relic_reward(g, id)`,
`run::has_event_pet(g)`, `run::is_before_act3_treasure_chest(g)`, `shop::purchase(cx, info, cost, ignore_cost, cancelable)`,
`shop::create_inventory` / `shop::browse` / `shop::entries`, `PotionCmd::try_to_procure_at`, `run::generate_map(cx)`.

### Engine helpers that replaced per-package copies

Use these instead of writing a local version in `helpers_<pkg>.rs` (a helper file is for compositions
only one package uses):

| C# | Rust |
|---|---|
| `AttackCommand.CreateContextAsync(CombatState, ctx, this)` (`await using`) | `let mut context = DamageCmd::create_context(cx, me)?;` (runs `Hook.BeforeAttack`) |
| `attackContext.AddHit(results)` | `context.add_hit(results)` |
| end of the `await using` scope (`AttackContext.DisposeAsync`) | `DamageCmd::dispose_context(cx, context)?` (runs `Hook.AfterAttack`) |
| `AfterAttack(ctx, AttackCommand command)` | `fn after_attack(&self, cx, me, command: &mut DamageCmd::AttackCommand)`: the command itself, so `item.RemoveAll(..)` on `command.Results` is `command.results[i].retain(..)` |
| keeping an `AttackCommand` reference between `BeforeAttack` and `AfterAttack` (`commandToModify == command`) | store `command.serial()` in a `data` slot (0 = null) and compare it |
| `new DamageCmd.Attack(dmg).FromMonster(this).Execute(null)` / `.WithHitCount(n)` | `monster::attack(cx, me, dmg)` / `monster::multi_attack(cx, me, dmg, n)` |
| `new StatusIntent(count)` | `Intent::Status(count.into())` (an `i32`, an `AscValue` or `Amt::Dyn`) |
| `state.GetNextState(Owner, rng)` | `monster::next_state_id(cx.g, me, state)` |
| `MoveStateMachine.ForceCurrentState(state)` | `monster::force_current_state(cx.g, me, state)` |
| `Creature.SlotName` | `monster::slot_name(g, c)` |
| `((KnowledgeDemon.IChoosable)card).OnChosen()` | `fn on_chosen` on `CardBehavior`; call with `card_b(id).on_chosen(cx, card)?` |
| `OnEventFinished()` override | `fn on_event_finished` on `EventBehavior` (run once by `event::finish`) |
| `RunManager.Abandon()` | `run::abandon(cx.g)` |
| `list.TakeRandom(n, rng)` | `rng.take_random(vec, n)` (shuffles the whole list, then takes) |
| `(decimal)someDouble` | `Dec::from_f64(x)` (`Dec::from_f32` for a `float`) |
| `a % b` on decimals | `a % b` on `Dec` |
| a power's fractional `decimal` field | `cx.power_mut(p).dec` (one `Dec` slot per instance) |
| `card.CanBeGeneratedByModifiers` | `id.def().can_be_generated_by_modifiers` |
| `card.VisualCardPool` | `id.def().visual_pool` |
| `cardPool.IsColorless` | `pool.is_colorless()` (`CardPoolId`) |
| `relic.AddsPet` / `relic.SpawnsPets` | `id.def().adds_pet` / `id.def().spawns_pets` |
| `relic.IsTradable` | `shared::relics::is_tradable(g, &relic_inst)` |
| `ArchaicTooth.TranscendenceUpgrades` | `shared::relics::TRANSCENDENCE_UPGRADES`; `GetTranscendenceStarterCard` is `shared::relics::archaic_tooth::transcendence_starter_card(g)` |
| `TouchOfOrobas.GetUpgradedStarterRelic(r)` | `shared::relics::touch_of_orobas::upgraded_starter_relic(r)` |
| `PaelsTooth.SerializableCards` slots | `shared::relics::paels_tooth::{MAX_CARDS, stored}` |
| `MadScience.TinkerTimeType` / `TinkerTimeRider`, `TinkerTime.RiderEffect` | `shared::mad_science::{TINKER_TIME_TYPE, TINKER_TIME_RIDER, RiderEffect}` |
| Hive monster members used by their powers (`tunneler.GetStunned()`, `slumberingBeetle.WakeUpMove`, ...) | `shared::hive::*` (slot constants, stun-move names, `slumbering_beetle_wake_up_move`) |
| `Wither.FakeUpgrade()` (called by `Aeonglass`) | `shared::wither::fake_upgrade(g, card)` |
| `DampenPower.AddCaster(creature)` (called by `MagiKnight`) | `shared::dampen::add_caster(g, power, creature)` |
| `CeremonialBeast` / `LagavulinMatriarch` members used by `PlowPower` / `AsleepPower` | `shared::monsters::{ceremonial_beast, lagavulin_matriarch}::*` (slot constants, stun-move names) |
| `PowerCmd.Apply<T>(ctx, Owner.Creature, amount, Owner.Creature, this)` in a card | `PowerCmd::apply_self(cx, me, PowerId::T, amount)?` |
| `card.Tags.Contains(CardTag.Shiv)` | `shared::shiv::is_shiv(g, card)` |
| `dealer == Owner \|\| Owner.Pets.Contains(dealer)` | `g.is_owner_or_pet(owner, dealer)` |
| `PlayerCombatState.AllCards` (snapshot) | `g.all_combat_cards()` |
| `UnlockState.Characters` | `run::unlocked_characters()` |
| `RelicGrabBag.HasAvailableRelics(runState)` | `relic_bag::has_available_relics(g)` |
| `CardCmd.TransformToRandom(card, rng)` / `TransformTo<T>(card)` on a deck card (out of combat) | `CardCmd::transform_to_random(cx, card, RngSel::..)` / `CardCmd::transform_to(cx, card, CardId::T)` |
| `power.GetTypeForAmount(n)` / `TypeForCurrentAmount` | `PowerCmd::type_for_amount(g, p, n)` / `type_for_current_amount(g, p)` (`type_for_amount_of(id, ty, n)` without an instance) |

### Run-level hooks (relics, cards, powers outside combat)

Hooks whose C# form mutates a list or returns a model take a `&mut` argument and, where the C#
returns `bool`/"modified", a `modified: &mut bool` out-parameter you must set when you changed
something. See `hooks.rs` (search "run-level hooks") for the full list: `try_modify_rewards(_late)`,
`modify_card_reward_creation_options(_late)`, `try_modify_card_reward_options(_late)`,
`try_modify_card_reward_alternatives`, `try_modify_card_being_added_to_deck(_late)` (set
`replacement`), `modify_merchant_card_pool`, `modify_merchant_card_creation_results`,
`modify_merchant_price`, `should_refill_merchant_entry`, `after_item_purchased`,
`try_modify_rest_site_options`, `try_modify_rest_site_heal_rewards`, `modify_generated_map(_late)`,
`after_map_generated`, `modify_next_event`, `modify_unknown_map_point_room_types`,
`should_allow_ancient`, `after_reward_taken`, `after_room_entered`, `after_act_entered`, ...
Run state lives in `cx.run()` / `cx.run_mut()` (`run/types.rs`): map, act states, relic grab bags,
odds, `card_shop_removals_used`, the open `shop`. A sandbox game has no run (`cx.in_run()` is false),
so guard run access in hooks that can also fire in sandbox combats.
Relics that add a rest-site option implement `on_rest_site_option`; relics that add a card-reward
alternative implement `on_card_reward_alternative` (see `RelicBehavior`).
Player choices outside combat use the same commands (`CardSelectCmd::from_deck_for_*`, `rewards::offer_custom`).

## When the engine is missing something

Do not work around it and do not edit `sts2-core`. Instead:

1. Add an entry to `port/core_requests/<pkg>.md`: what C# member you need, which classes need it,
   and the signature you would like.
2. In the class, port everything else, put `// BLOCKED(core): <short request id>` at the missing
   spot, and set line 1 to `// PORT-STATUS: blocked`.
3. Carry on with the other classes.

## Tests

Put tests in `crates/sts2/tests/pkg_<pkg>.rs` (start with `mod common; use common::*; use sts2::*;`).

- Every class: at least one behaviour test asserting **numbers taken from the C#** (and the
  upgraded numbers for cards).
- Classes with a player choice, RNG, per-instance state or several hooks: one test per branch/hook.
- Monsters: assert the move sequence over at least 6 turns, at ascension 0 and at ascension 10
  (`spec.ascension`), including damage dealt.
- Use `game(seed, character, &deck, &relics)` + `fight(&mut sim, &[MonsterId::BigDummy])` for a
  controlled setup; a deck of 5 cards is drawn entirely on turn 1. `MonsterId::BigDummy` has 9999 HP
  and does nothing; `SingleAttackMoveMonster` hits for 1 each turn; `TenHpMonster`/`OneHpMonster` die easily.
- To set up state directly use `sim.with_cx(|cx| ...)` (runs engine commands with hooks) or mutate
  `sim.g`; see `tests/common/mod.rs` (`apply_power`, `next_move`, `end_turns`, `game_asc`, ...) and
  add your own helpers inside your test file (not in `common/`).
- Tests must be deterministic (fixed seeds).

Build and test only what you need, with limited parallelism (this machine has no swap):

```
export CARGO_BUILD_JOBS=3
cargo test -p sts2 --test pkg_<pkg> -- --test-threads=3
cargo xtask gate <pkg> --no-build      # fast lint pass
cargo xtask gate <pkg> --base master   # full gate incl. ownership check (must pass before you finish)
```

## Finishing

- `cargo xtask gate <pkg>` passes (blocked files are allowed if they carry the marker and a core request).
- `port/notes/<pkg>.md` lists: anything you deliberately dropped and why (`// DROPPED(HookName): reason`
  in the file for dropped hooks), every place you were unsure, and anything in the C# that looked like a bug.
- Commit your work on your branch from the `game/` directory (`git add -A . && git commit`), in batches with their tests. Do not push, merge, or rebase.
- Report: counts of done/blocked, the core requests you filed, and your uncertainties. Do not
  describe a class as done unless its tests pass.
