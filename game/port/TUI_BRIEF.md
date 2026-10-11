# TUI brief (`crates/sts2-tui`)

Build a full-screen terminal client for the simulator: a human can play a whole run with the
keyboard, and every keypress maps to exactly one entry of `Sim::legal_actions()`.

## Scope and ownership

You own: `crates/sts2-tui/**` (new crate, binary `sts2-tui`), `tools/gen_loc.py` (new), and one new
read-only module `crates/sts2-core/src/view.rs` (+ its `pub mod view;` line in `lib.rs`) for
query helpers the UI needs and the engine lacks. You may add `ratatui`, `crossterm` and `clap`
(or hand-rolled arg parsing) to the workspace `Cargo.toml`. Do not change any other engine or
content file; if the engine is wrong or missing something that is not a pure query, write it down
in `port/core_requests/tui.md` and work around it in the UI.

## Engine API (read `crates/sts2-core/src/api.rs` first)

- `sts2::init()`, `Sim::new_run(seed, character, ascension)`, `Sim::sandbox(&SandboxSpec)` +
  `start_combat`, `sim.context() -> Context`, `sim.legal_actions() -> &[Action]`, `sim.step(action)`,
  `sim.pending_choice() -> Option<(&ChoiceRequest, &[u16])>`, `sim.drain_events() -> Vec<LogEvent>`,
  `sim.save(path)` / `Sim::load(path)`, `sim.clone()`.
- `Context`: `Map`, `CombatPlay`, `Choice(SelectKind)`, `RunOver { victory }`, (`CombatOver`/`GameOver`
  in sandbox). `SelectKind` tells you which screen a choice belongs to: card selections (several
  kinds; `ChoiceRequest.cards`, `min`/`max`, `can_skip`, `prompt`, `pile`, `groups` for bundles),
  and the run screens `Rewards`, `CardReward`, `Shop`, `RestSite`, `Treasure`, `Event`,
  `DiscardPotion`, whose options are `ChoiceRequest.items: Vec<ChoiceItem>` (and `page` = the
  localization key of an event page).
- `Action`: `PlayCard { hand, target }`, `UsePotion`, `DiscardPotion`, `EndTurn`, `Select { idx }`,
  `Confirm`, `Skip`, `Travel { col, row }`.
- State is public plain data: `sim.g` (`state.rs`): `player` (gold, relics, potions, deck),
  `creatures` (hp, block, powers; index 0 is the player), `cards` arena (`g.card(uid)`),
  `combat` (hand/draw/discard/exhaust, energy, stars, orbs, enemies, monsters' next moves and
  intents - see `monster.rs`), `run()` (`run/types.rs`: `map`, `visited`, acts, shop inventory,
  offered rewards, current event). Static data: `CardId::X.def()` etc. in `gen/`.
- Card numbers shown to the player must be the *previewed* values (damage after Strength/Vulnerable
  on the hovered target, block after Dexterity/Frail, current energy cost). Look for existing
  preview/query functions in `card.rs`, `vars.rs`, `query.rs`, `dispatch.rs`
  (`modify_damage`, `modify_block` with `CardPreviewMode`), and wrap what you need in `view.rs`.

## Localization

English text lives in `/home/cmcarrico/Source/sts2rl/.reference/pck/localization/eng/*.json`
(gitignored reference data). Write `tools/gen_loc.py` that copies the tables the UI needs
(cards, relics, powers, potions, monsters, encounters, events, ancients, enchantments, afflictions,
orbs, characters, card_keywords, intents, static_hover_tips, acts, ascension, map, rest_site_ui,
merchant_room, gameplay_ui, card_selection, card_reward_ui, game_over_screen, combat_messages)
into `crates/sts2-tui/assets/loc/` and embed them with `include_str!`. Keys are
`<SLUG>.title`, `<SLUG>.description`, ... where the slug is `CardId::X.slug()` etc.

Descriptions use SmartFormat-style templates and BBCode: `{Damage:diff()}`, `{Cards:plural:card|cards}`,
`{Energy:energyIcons()}`, `{Stars:starIcons()}`, `{IfUpgraded:show:A|B}`, `{X:cond:...}`,
`{X:choose(...):...}`, `{X:abs()}`, `{X:percentMore()}`, `[gold]..[/gold]`, `[blue]`, `[red]`,
`[green]`, `[b]`, `[i]`, `[sine]`, `[jitter]`, image tags, `NL`. Write a small formatter that
evaluates these against a card's/relic's/power's/potion's/event's dynamic vars (the formatter
semantics are in the decompiled sources under
`/home/cmcarrico/Source/sts2rl/.reference/src/MegaCrit.Sts2.Core.Localization*`; grep for
`IFormatter` implementations) and maps colour tags to terminal styles. No raw `{`, `}`, `[tag]`
may reach the screen.

## Screens

One per decision context, all showing a persistent top bar (character, HP, gold, potions, relic
count, floor/act, ascension, seed):

- **Map**: the act map as a grid of node glyphs with edges, visited path highlighted, selectable
  next nodes; legend.
- **Combat**: enemies (name, HP bar, block, powers with amounts, intent with previewed damage x
  hits), player (HP, block, energy, stars, powers, orbs with passive/evoke values, Osty/pets),
  hand as a row of cards (cost, name, type, previewed description; unplayable cards dimmed),
  pile counts with viewers for draw (sorted, as the game shows it)/discard/exhaust, potions,
  relics, and a scrolling combat log fed by `drain_events()`. Selecting a targeted card or potion
  enters target selection among the legal targets.
- **Card selection overlays** for every `SelectKind` card choice (single, multi with confirm,
  bundles, skip).
- **Rewards**, **card reward** (with alternatives), **shop** (prices, affordability, removal),
  **rest site**, **treasure**, **event** (page text + options, locked options greyed, relic
  previews), **potion discard**, **game over / victory** summary.
- Inspectors available everywhere: deck (`d`), relics (`r`), potions, map (`m`), a detail popup
  for the highlighted card/relic/power/monster, help (`?`). Save (`S`) / load (`L`) / quit (`q`).

Keys: arrows or `hjkl` to move, `enter`/`space` to act, number keys for direct picks, `e` end turn,
`tab` cycles focus regions, `esc` backs out. Mouse is optional.

## Program

`sts2-tui [--seed S] [--character ironclad|silent|defect|necrobinder|regent] [--ascension N]
[--load FILE] [--sandbox ENCOUNTER] [--agent random [--delay MS]]`. Without `--seed`, pick a
random seed and show it. `--agent random` plays automatically with uniformly random legal actions
(useful as a demo and for testing).

Structure the code so that rendering is a pure function of `(&Sim, &UiState)` and input handling
returns `Option<Action>`; keep the terminal setup/teardown panic-safe (restore the terminal on panic).

## Tests (must pass, no real terminal needed)

- Formatter: every card (base and upgraded), relic, power, potion, enchantment, affliction, orb,
  monster name, event page/option key that exists in the tables renders without leftover `{`, `}`
  or `[...]` tags, and a few exact-output cases (e.g. Strike "Deal 6 damage.", Bash).
- Headless play: with `ratatui::backend::TestBackend` (at 80x24, 120x40 and 200x60), run several
  random-agent runs for each character, rendering every frame; no panics, and at every step the
  set of actions reachable through the UI's key handling equals `legal_actions()`.
- Unknown/unported content must still render (fall back to the slug).

Resource limits: `export CARGO_BUILD_JOBS=3`; nothing in `/tmp`. Commit on your branch from
`game/` (`git add -A . && git commit`); do not push, merge or rebase. Final report: what is
implemented per screen, test results, engine gaps you hit (also in `port/core_requests/tui.md`),
and known limitations.
