# Multiplayer content pass: brief

The single-player port collapsed everything that depends on *which player* a model belongs to or
on *how many players* there are. The engine (`sts2-core`) is now multiplayer-aware: N players per
game, each with their own deck, relics, potions, piles, energy, orbs, pets and RNG set; hooks that
take a `Player` in C# receive it; commands take the player they act for. This pass makes the
**content** multiplayer-correct, file by file, against the C# kept in each file's header.

Single-player behaviour must not change at all. With one player every owner comparison is true and
every player count is 1, so a faithful port of the C# multiplayer logic is automatically a no-op
for one player — but check it.

## The model

- `PlayerId(u8)`: a player's slot. Player `k` is creature `k` (`p.creature()`).
- Ownership lookups on `Game` (also through `Cx`):
  - `owner(m)` → `PlayerId` (`AbstractModel.Owner`): `m` is a `CardUid`, `RelicRef`, `PotionRef`,
    `OrbRef` or a `PowerRef` on a player or pet. Panics for monsters and powers on monsters.
  - `owner_of(m)` → `Option<PlayerId>` (the non-panicking form).
  - `owner_creature(m)` → `Owner.Creature`.
  - `controller_of(creature)` → the player a creature is or (for a pet) belongs to
    (`creature.Player ?? creature.PetOwner`); `player_of(creature)` → `creature.Player` only.
  - `pet_owner_creature(creature)` → `PetOwner.Creature`.
- Per-player state: `g.player(p)` / `player_mut(p)` (`Player`: deck, relics, potions, gold, odds,
  relic bag, rngs, ...), `g.pc(p)` / `pc_mut(p)` (`PlayerCombatState`: hand, draw, discard, exhaust,
  play, energy, stars, orbs, orb_capacity, pets, ready flag).
- All players: `g.player_ids()` (slot order), `g.player_creatures()` (`CombatState.PlayerCreatures`),
  `g.players.len()` (`Players.Count`), `g.is_multiplayer()`.
- Per-player helpers that replace the single-player ones: `osty_of(p)`, `is_osty_alive_of(p)`,
  `get_relic_of(p, id)`, `has_relic_of(p, id)`, `combat_cards_of(p)`, `card::living_teammates(g, p)`
  (other living players: `AnyAlly` targets), `g.player_rng(p, PStream::X)`,
  `RngSel::Player(p, PStream::X)`, `factory::character_cards(g, p)`.
- Events: `event::owner(g)` is the event's `Owner` (the player it runs for).
- `C#` `Owner` in a **power** is the *creature* the power sits on (`me.owner`); `Owner.Player` is
  `cx.controller_of(me.owner)` / `cx.owner(me)` (player or pet owner), `None` for a monster.
- Commands that act for a player take it: `PlayerCmd::*(cx, p, ..)` (energy, stars, gold),
  `CardPileCmd::draw / draw_one / shuffle / auto_play_from_draw_pile / add_to_combat_and_preview /
  add_curse(s)_to_deck(cx, p, ..)`, `combat::create_card(g, p, id)`, `run::create_card(g, p, id)`,
  every `CardSelectCmd::*(cx, p, ..)` (`p` is the player who chooses), `PotionCmd::try_to_procure(cx, p, ..)`,
  `RelicCmd::obtain*(cx, p, ..)`, `OrbCmd::channel / evoke_next / evoke_last / add_slots /
  remove_slots(cx, p, ..)`, `OstyCmd::summon(cx, p, ..)`, `PlayerCmd::add_pet(cx, p, ..)`,
  `forge::forge(cx, p, ..)`, `shiv::create_in_hand(cx, p, ..)`, `soul::create(g, p, ..)`.
  Commands on a card (`CardPileCmd::add`, `CardCmd::*`) use the card's own owner.
- Hooks: the ~50 hooks whose C# override takes a `Player player` get `player: PlayerId` right after
  the model handle (`fn modify_hand_draw(&self, g: &Game, me: RelicRef, _player: PlayerId, count: Dec)`).
  The codemod named it `_player`; rename it when you use it.
- Multiplayer power scaling: `PowerBehavior::should_scale_in_multiplayer()` and
  `PowerBehavior::scaled_amount_for_multiplayer(g, applier, amount, target, card_source)` (base:
  `amount * players` when scaling, `amount` otherwise). `PowerCmd::apply` consults it for powers
  that enemies receive in a multiplayer fight.
- Monster HP: `combat::scale_hp_for_multiplayer(g, hp, encounter)` (`Creature.ScaleHpForMultiplayer`,
  the identity for one player) is applied to every enemy at spawn; call it where the C# calls
  `ScaleHpForMultiplayer` explicitly (respawns, hatchlings, event dummies).

## What to do in each file

1. **Placeholders.** Replace every `PlayerId::SOLO` and every deprecated single-player helper
   (`player_creature()`, `osty()`, `is_osty_alive()`, `is_osty_missing()`, `get_relic(..)`,
   `has_relic(..)`, `all_combat_cards()`) with the player the C# means. Read the C#: `Owner`,
   `Owner.Creature`, `base.Owner`, `cardPlay.Card.Owner`, `player`, `target.Player`, `dealer.Player`,
   `choiceContext`'s player, `Owner.Player` in a power, `base.Owner` in an event, ...
   An earlier codemod already turned the obvious cases (a card/relic/potion/orb's own owner) into
   `owner(me)` / `owner_creature(me)`; check those you touch too.
2. **Owner filters.** The C# compares players and owners where single player could not tell them
   apart: `if (player != Owner) return ...`, `if (cardPlay.Card.Owner != Owner) return`,
   `if (card.Owner.Creature != Owner) ...`, `if (Owner != player) ...`. Restore every one of them.
   The usual form in a hook that received the player:
   ```rust
   fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
       // MP: `if (player != Owner) return count;`
       if player != g.owner(me) {
           return count;
       }
       ...
   ```
3. **Player counts and per-player loops.** `Players.Count`, `foreach (Player p in ...Players)`,
   `PlayerCreatures`, `GetTeammatesOf`: port them literally (`g.players.len()`, `g.player_ids()`,
   `g.player_creatures()`, `cx.teammates_of(c)` filtered as the C# does).
4. **Multiplayer scaling.** Port `ShouldScaleInMultiplayer` / `GetScaledAmountForMultiplayer`
   overrides into the two `PowerBehavior` methods; `ScaleHpForMultiplayer` calls into
   `combat::scale_hp_for_multiplayer`.
5. **Multiplayer-only classes** (cards with `MultiplayerConstraint.MultiplayerOnly`, the powers only
   they apply, `MassiveScroll`): port them for real (they were ported against one player). `AnyAlly`
   cards now get teammate targets (`play.target`).
6. **Acknowledge** every C# multiplayer marker in the Rust code with a comment on or above the
   line that handles it:
   - `// MP: <what the C# does>` — ported;
   - `// MP-OK: <why>` — nothing to do (for example a creature comparison that the port already does);
   - `// MP-APPROX: <why>` — approximated because the C# needed is not in the header.
   Replace the old `// DROPPED: ... one player ...` notes you resolve.
7. Things you cannot do without the engine changing: do the best faithful thing you can, mark it
   `// MP-APPROX:`, and write the request in `port/core_requests/mp-<your group>.md`. **Do not edit
   `crates/sts2-core`** (other groups work in parallel; core changes are made by the lead).

## Checks (all must pass before you finish)

```
python3 tools/mp_audit.py <your packages> --list   # 0 files open, 0 placeholders for your packages
cargo build --workspace --all-targets 2>&1 | grep -c "use of deprecated"   # none left in your files
cargo test --release -p sts2 --test sp_digest       # single-player behaviour unchanged (must pass)
cargo test --workspace                              # everything green
cargo run --release -p sts2 --example fuzz -- 400   # no invariant or replay failure
```

Add two-player tests for what you restored in `crates/sts2/tests/mp_<group>.rs` (use
`Sim::sandbox_coop(&[spec_a, spec_b])`, `sim.step_as(p, action)`, `sim.legal_actions_for(p)`,
`sim.with_cx(|cx| ...)`): at least one per kind of thing restored (an owner filter of a player hook,
a card-owner filter, a player count, each multiplayer-only card and power, each scaling override).
Look at `crates/sts2/tests/mp_basic.rs` for the setup; un-ignore its tests that your work fixes.

Only edit the files of your packages (`port/ownership.json`; files are found by class name under
`crates/sts2-content-*/src`), their helper files, your new test file, and your
`port/core_requests/mp-<group>.md`. Commit on your branch when done.
