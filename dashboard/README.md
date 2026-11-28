# sts2 run dashboard

Read recorded runs one decision at a time: the map and the path taken, each floor's decisions
(what was offered, what was picked, what it changed), what every card, relic and power did in
each fight, and HP, gold and deck size over the run. Batches that are still recording update
live. The run files come from `sts2-runlog` (see `game/crates/sts2-runlog/README.md`).

```sh
# Record some runs (written to runlogs/ at the repository root).
cd game && cargo run --release -p sts2-runlog -- run --policy mix --runs 500 --name my-batch

# Build the web app once, then serve everything on http://127.0.0.1:6061/
cd dashboard/web && npm install && npm run build
cd ../server && uv run sts2-dash            # --logdir DIR, --port N, --host H
```

## Pages

- **Batches and runs** (`/b/<batch>`): the batch list on the left, live run counts, and a table
  of runs you can sort and filter (outcome, character, policy, ascension, seed). Click a run to
  open it.
- **A run** (`/b/<batch>/r/<id>?f=<floor index>`):
  - The act map on the left: the path in bold with floor numbers, the room type as a glyph
    (M monster, E elite, B boss, ? unknown, $ merchant, R rest site, T treasure, A ancient). A
    visited `?` shows what it turned out to be.
  - The selected floor on the right: HP/gold/deck on arriving → leaving, and what changed, then
    everything that happened in order. That includes the map choice that led there, each
    decision with its options (✓ = picked, hover for card and relic text), and each fight with
    a table of what every source did (damage, block, how often it went off, how many amounts it
    changed). The enemies' table is one click away.
  - HP, gold and deck size per floor along the bottom, with act boundaries and fights marked
    (red: the fight that was lost). Click to jump to a floor.
  - **Deck & relics** (or `D`): the final deck, relics and potions, and every change with the
    floor and decision that made it.
  - `←` / `→` move between floors. In co-op, the P1/P2 buttons switch whose numbers are shown.
- **A fight** (`/b/<batch>/r/<id>/fight/<n>?a=<action>`, from "Step through" on any fight):
  - The actions on the left, by round: each round's HP change, with the selected round expanded.
  - The board *before* the selected action: enemies (HP, block, intent with its real damage,
    next move, powers), the players (energy, powers, orbs, potions, pile sizes; click those for
    the piles' contents), and the hand (cost, unplayable cards dimmed, the played card and its
    target highlighted).
  - The options the player had, with the one taken marked (and an agent's probabilities, once
    agent runs are recorded).
  - What it did, line by line with each effect's source; an end of turn also shows the enemy
    turn and the next turn's start.
  - Your HP and the enemies' HP across the fight along the top; click to jump.
  - `←` / `→` step through actions, `Shift+←` / `Shift+→` jump a round, `Esc` goes back to the floor.

Tanky runs (huge HP pool) show HP as `—`, since their numbers mean nothing.

## Development

```sh
cd dashboard/server && uv run sts2-dash --dev     # API only, port 6061
cd dashboard/web && npm run dev                   # http://localhost:5173, /api proxied
```

- `server/`: FastAPI. `sts2dash/store.py` reads the log directory: batch discovery, the runs
  table (DuckDB over `index.jsonl`, re-read on every request), and run files, which are sent
  gzipped as they are on disk for the browser to decompress. Tests: `uv run pytest`.
- `web/`: React + TypeScript + Vite. `src/schema.gen.ts` is generated from the Rust schema.
  After changing `game/crates/sts2-runlog/src/schema.rs`, run
  `cargo test -p sts2-runlog --features ts` and commit the result. Pure functions over a run
  document live in `src/derive/` (tests: `npm test`). Checks: `npm run typecheck`, `npm run build`.
