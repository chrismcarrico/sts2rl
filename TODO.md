# TODO

Open work and known issues for the run recorder (`game/crates/sts2-runlog`), the dashboard
(`dashboard/`) and agent recording (`env/`). Fixed bugs are logged at the bottom so they are not
reintroduced.

## Open

### Recording
- [ ] Co-op agent recording: `examples/record_agent.py` only drives the single-agent `Sts2Env`;
      the multi-agent env (`sts2rl/ma_env.py`) needs per-player policy outputs.
- [ ] Follow individual card copies through a run: deck lists are card keys only, so a copy
      can't be traced (picked on floor 3, played 40 times), and enchantments/afflictions outside
      the hand aren't recorded (`CardInst.enchant`).
- [ ] Co-op intents: enemy intent damage is computed against player 0 only
      (`view::monster_intents`); use `monster_intents_on` per player.
- [ ] Event text: record the event page text and how it closed (`text::event_page_for`,
      `text::event_closing`); an event's outcome is only a before/after diff today.
- [ ] Relic counters and used-up state in the snapshots (`view::relic_counter`,
      `view::relic_used_up`).
- [ ] Relics that only change a number the engine asks for (Ring of the Snake's extra draws,
      energy-gain modifiers) don't show as triggers.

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
- [ ] Agent batches recorded during development point at a checkpoint in a temporary folder
      (`policy.details.checkpoint`); the link breaks once it's cleaned up.
- [ ] `game/crates/sts2-agent/src/play.rs` has its own copy of the old "1 run in 8 is tanky"
      scripted mix, separate from `sts2-runlog`'s augments.
- [ ] The `--max-run-secs` budget depends on machine speed, so whether a run is "truncated" isn't
      reproducible across machines.
- [ ] The dashboard server keeps each batch's fact tables in memory only; a restart re-reads
      every run (about 1 s per 500 runs).

## Fixed (log)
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
