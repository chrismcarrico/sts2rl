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
  - The act map on the left: the path in bold with floor numbers, the room type as an icon
    (monster, elite, boss, unknown, merchant, rest site, treasure, ancient). A visited `?` shows
    what it turned out to be.
  - The selected floor on the right: HP/gold/deck on arriving → leaving, and what changed, then
    everything that happened in order. The map choice that led there is one line. A rewards
    screen is one block (what was taken, the card picked and the ones passed over, what was
    left), and so is a shop visit (what was bought and for how much, what was left on sale).
    Other decisions show their options (✓ = picked, hover for card and relic text). Each fight
    has a table of what every source did (damage, block, how often it went off, how many amounts
    it changed), with the enemies' table one click away. Edges and dots carry meaning: card type
    (attack, skill, power), rarity, relics, potions, gold.
  - **Story** (the Map/Story switch, or `S`): one line per floor, with the room, HP, gold, fight
    results, choices and what changed. Click a floor to open it on the map.
  - `[` / `]` (or the ‹ run › buttons) go to the previous or next run of the batch.
  - HP, gold and deck size per floor along the bottom, with act boundaries and fights marked
    (red: the fight that was lost). Click to jump to a floor. A run whose augments make HP
    meaningless (tanky) shows the damage taken in each floor's fights instead of HP.
  - **Deck & relics** (or `D`): the final deck, relics and potions, and every change with the
    floor and decision that made it. Click a card to follow each copy of it through the run
    (when it was added, upgraded, enchanted, and how often it was played on each floor).
  - `←` / `→` move between floors. In co-op, the P1/P2 buttons switch whose numbers are shown.
- **A fight** (`/b/<batch>/r/<id>/fight/<n>?a=<action>`, from "Step through" on any fight):
  - The actions on the left, by round: each round's HP change, with the selected round expanded.
  - The board *before* the selected action: enemies (HP, block, intent with its real damage,
    next move, powers), the players (energy, powers, orbs, potions, pile sizes; click those for
    the piles' contents), and the hand (cost, unplayable cards dimmed, the played card and its
    target highlighted). Badges show what the action changes: HP, block, deaths, and powers
    gained, changed or worn off (an end of turn includes the enemy turn). The player card shows
    the enemies' incoming damage against your block.
  - The options the player had, with the one taken marked (and an agent's probabilities, once
    agent runs are recorded).
  - What it did, line by line with each effect's source; an end of turn also shows the enemy
    turn and the next turn's start.
  - Your HP and the enemies' HP across the fight along the top; click to jump.
  - `←` / `→` step through actions, `Shift+←` / `Shift+→` jump a round, `Esc` goes back to the floor.

- **Across runs** (the tabs next to "Runs" on a batch: `/b/<batch>/stats/<view>`), filtered by
  character, policy, ascension and player count:
  - **Overview**: win rate, floor reached (where runs ended), the deadliest fights, and win rate
    by character and by policy.
  - **Cards**: per card, how often it was offered as a reward and picked, bought in shops, in
    final decks (and the win rate and floor of those runs), plays, damage and block per play,
    upgrades and removals.
  - **Relics**: offered and taken, runs that had it and how they did, and what it did per run
    (triggers, damage, block, heal, amounts modified).
  - **Fights**: per encounter, death rate, HP lost (absolute and as a share of max HP), damage
    taken (which counts augmented runs too), rounds.
  - **Choices**: which room types get taken from the map (and below half HP), card rewards
    skipped, and rest-site choices by HP.
  - **Agent** (batches recorded with an agent's probabilities): by decision kind, how sure it is
    (its favourite's probability, entropy) and how often it took its favourite or an action it
    rated under 10% / 5%; its value estimates in tenths per act against the win rate and floor
    of their runs; and the least likely actions it took, linked to their floors.

  Click a row in Cards, Relics or Fights for the runs (or fights) behind it, each linking to
  that run's floor or straight to the fight.

  Win rates "with" a card or relic are correlations: runs that last longer collect more of
  everything, and a batch that mixes policies mostly measures the policy (the page warns about
  that). Rate bars carry a 95% interval (Wilson) as a whisker, with the range and sample size
  on hover; a difference from the selection is coloured only when it is beyond chance, and rates
  from fewer than 10 samples are faint.

- **Compare** (`/compare?a=<batch>&b=<batch>&view=`, from "Compare…" on a batch, or Ctrl-K):
  two batches side by side under the same filters, such as two agent checkpoints. Overview (win
  rate, where runs ended, what ended them), Cards and Relics (pick rate, win rate with), Fights
  (death rate) and Agent, each as A, B and B − A; differences beyond chance are coloured, and a
  checkbox keeps only those.

- **Everywhere**: `?` lists the keys of the page you are on, and Ctrl-K (⌘K) jumps to a batch,
  a stats view, or a run by number, seed or character. Card, relic and power tips open on hover,
  on keyboard focus (Tab) or on a click or Enter, which pins them until Esc or a click
  elsewhere; on touch and narrow screens a pinned tip opens along the bottom of the screen.

**Augmented runs** (marked `*`; hover it for the augments) had their setup changed by a test setting, not by how they were
played: an *augment* (`sts2-runlog run --augment NAME`; see the recorder's README). The one so far
is `tanky`, a huge HP pool that lets weak policies reach the later acts (`--policy mix` gives it
to one run in eight). Each run records its augments and the measures they make incomparable. The
batch summary's win rate and floor leave augmented runs out, and so do the cross-run tabs unless
"Augmented runs" is set to included or only. HP shows as `—`, and stays out of HP numbers even
when augmented runs are included, wherever an augment makes it incomparable.

**Agent runs** (recorded by `env/examples/record_agent.py`) show what the agent thought:
each option of a decision and each fight option carries the probability the agent gave it, picks
it gave under 10% are outlined, and its value estimate is shown on decisions and in the fight
view. The fight's action list shows the probability of each action taken. A combat-mode batch
(staged fights, each with a `scenario` augment) has no map; since it has nothing but augmented
runs, the cross-run tabs include them by default.

## Development

```sh
cd dashboard/server && uv run sts2-dash --dev     # API only, port 6061
cd dashboard/web && npm run dev                   # http://localhost:5173, /api proxied
```

- `server/`: FastAPI. `sts2dash/store.py` reads the log directory: batch discovery, the runs
  table (DuckDB over `index.jsonl`, re-read on every request), and run files, which are sent
  gzipped as they are on disk for the browser to decompress. `sts2dash/facts.py` flattens run
  documents into tables (offers, final decks and relics, per-source stats, fights, floors) in an
  in-memory DuckDB per batch, loading new runs as they appear (about 1 s per 500 runs). The
  cross-run views are SQL over those tables, in `sts2dash/stats.py`. Tests: `uv run pytest`.
- `web/`: React + TypeScript + Vite. `src/schema.gen.ts` is generated from the Rust schema.
  After changing `game/crates/sts2-runlog/src/schema.rs`, run
  `cargo test -p sts2-runlog --features ts` and commit the result. Pure functions over a run
  document live in `src/derive/` (tests: `npm test`). Checks: `npm run typecheck`, `npm run build`.
