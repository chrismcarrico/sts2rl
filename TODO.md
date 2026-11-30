# TODO

Open work and known issues for the run recorder (`game/crates/sts2-runlog`), the dashboard
(`dashboard/`) and agent recording (`env/`). Fixed bugs are logged at the bottom so they are not
reintroduced.

## Open

### Dashboard
- [ ] Compare batches side by side (two agent checkpoints): win rate, floor, pick rates, death
      rates, with the differences highlighted.
- [ ] Cross-run views of agent behaviour: how confident it is per decision kind, how often it
      takes picks it rated as unlikely, value estimate vs actual outcome.
- [ ] Hover tooltips: click to pin, keyboard access, narrow/touch screens.
- [ ] Simple SVG icons for intents (attack/block/buff) and room types.
- [ ] `?` keyboard-help overlay; Ctrl-K to jump to a batch or run.
- [ ] Confidence intervals on rates instead of only fading low-sample ones.
- [ ] Augmented runs with incomparable HP (tanky): show HP lost per floor or fight instead of
      the flat HP chart.

## Known issues
- [ ] Hover tooltips have only been checked in code, never in a real browser (screenshots were
      headless).
- [ ] The schema v4 views (event text, relic counters on the board, co-op intent damage on hover,
      the card-copy panel in the deck drawer) are covered by tests and the API but have not been
      looked at in a browser.
- [ ] Agent batches recorded during development point at a checkpoint in a temporary folder
      (`policy.details.checkpoint`); the link breaks once it's cleaned up.
- [ ] `game/crates/sts2-agent/src/play.rs` has its own copy of the old "1 run in 8 is tanky"
      scripted mix, separate from `sts2-runlog`'s augments.
- [ ] The `--max-run-secs` budget depends on machine speed, so whether a run is "truncated" isn't
      reproducible across machines.
- [ ] The dashboard server keeps each batch's fact tables in memory only; a restart re-reads
      every run (about 1 s per 500 runs).

## Fixed (log)
- Co-op agent recording: `Sts2MultiAgentEnv` takes a `recorder`, `record_agent.py --players N`
  plays it (and loads a co-op checkpoint's `shared` module, or `--module-id`), and a policy
  output can name its player so it goes to that player's step.
- Relics that only change a number the engine asks for were invisible. The engine now logs the
  models that changed max energy (with the refill), energy gained, gold gained, and the turn's
  draw (a new `HandDraw` log event, only when modified); they count as `modified` in the source
  stats. The single-player digest was re-recorded for the new log event (state unchanged: the
  digest matched with `HandDraw` filtered out).
- Event decisions record their page text (`page`) and the text the event closed with
  (`closing`). An event whose last option opens a card selection only finishes after that
  selection, so its closing is filled in later on the same floor. Ancients end in dialogue and
  have no closing text.
- Schema v4: deck cards carry a per-run `copy` number (kept through upgrades, linked from hand
  cards and plays) and their enchantments/afflictions; relics carry their counter and used-up
  state; intent damage is given against each player, not only player 0.
- The `sandbox_fights_are_recorded` test failed when run on its own: it never called `sts2::init()`.
- `Sim::step_index` in `sts2-py` called the engine directly instead of going through `take`, so
  recordings had 0 steps. Every step now goes through `take`.
- `sts2-runlog replay` rebuilt each run's characters from the batch spec, but the RL env picks
  them at random; it now uses each run's own characters and ascension. It also compared the
  agent's probabilities, which can't be replayed; it now ignores policy outputs.
- Recording an agent was slow (78 s for 40 short fights): torch spread each single-observation
  forward pass over every core. `record_agent.py` uses one thread (4.4 s).
- A boss card reward taken after the act changed put its deck change on an empty act-start
  pseudo-floor, separate from its decision. Empty act-start floors are merged into the boss floor.
- The dashboard's deck history counted a card twice when it was added and then upgraded on the
  same floor; it now compares deck states instead of change labels.
- A won sandbox fight came out as "stuck"; `CombatOver { victory }` without a run now ends the run
  with the fight's outcome.
- Card rewards listed their options twice (cards and items), putting "Skip" at the wrong index.
- Per-action pile contents made one long fight 292 MB; piles are now sizes per action and
  contents once per round.
- Co-op map votes that didn't travel were filed on the floor being left.
