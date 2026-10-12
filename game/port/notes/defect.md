# Notes: defect

All classes are ported (cards, powers, relics, potions, the five orbs). Tests: `crates/sts2/tests/pkg_defect.rs`.
Review: `port/review/content-defect.md` (no reachable findings; its "Verdicts" table settles every item the porter
had marked as unsure: owner checks in powers, lazy LINQ in `Darkness` / `Scrape` / `EmotionChip`, `Uproar`'s two
shuffles, `PowerCell`, `AllForOne.Filter`, `HelixDrill`, `Metronome`'s damage overload, `StormPower` / `SubroutinePower`).

## Where per-instance state lives

- `DarkOrb._evokeVal` and `GlassOrb._passiveVal`: `OrbInst::value` (`initial_value` 6 / 4).
- `Claw._extraDamageFromClawPlays`: `CardInst::dec_state`. `GeneticAlgorithm.IncreasedBlock`: `state[0]`
  (`CurrentBlock` is always `1 + IncreasedBlock` and is only mirrored in the Block var).
- `FeralPower.Data.zeroCostAttacksPlayed`: `data[0]`. `StormPower` / `SubroutinePower`
  `Data.amountsForPlayedCards`: `PowerInst::cards`.
- `Metronome._orbsChanneled`: `state[0]`.

## Deliberate deviations

- `Metronome.display_amount` returns the counter while the combat is in progress and fewer than `OrbCount` orbs were
  channeled; the C# also shows it during the activation animation (`_isActivating`, dropped as presentation).
- `GoldPlatedCables`: `orb != Orbs[0]` throws in C# on an empty queue; the port answers "not the first orb"
  (unreachable: the hook only runs from the per-orb trigger loop).
- `ConsumingShadowPower`, `CoolantPower`, `HailstormPower` dereference `Owner.Player` without a check in C#; the
  port reads the player's orb queue.
- `StormPower` / `SubroutinePower`: `Dictionary.Add` would throw on a duplicate key; the port pushes (before/after
  hooks pair per play, so a duplicate cannot occur).
- `EnergySurge`, `Ignition` are multiplayer-only and ported literally for the single player.

## C# behaviour that looks odd and is preserved

- `DarkOrb.evoke_val` is the stored value: Focus only changes how fast it grows, never the evoke itself.
- `GlassOrb`: the stored passive value floors at 0, but Focus is added on top afterwards, so with positive Focus a
  "spent" Glass orb keeps dealing damage. `passive` ignores its `target` argument.
- `LightningOrb` with an explicit target (Tesla Coil) still does nothing if no opponent is hittable, and does not
  check that the given target is alive or hittable.
- `BulkUp` removes slots with `OrbCmd::remove_slots`, which drops trailing orbs without evoking them.
- `Dualcast` evokes with `dequeue: false` first, so `AfterOrbEvoked` fires for every evoke.
- `Voltaic` counts every Lightning channeled this combat (history), including ones channeled by earlier Voltaic plays.
- `EchoFormPower` counts first-in-series plays started this turn. `Ftl` counts *finished* plays this turn.
- `FeralPower` tests `resources.energy_value` of the play, not the card's printed cost.
- `StormPower` records its amount at `before_card_played` and only triggers for cards it recorded, so it does not
  trigger on the card that created it.
- `Chill` channels one Frost per *hittable* enemy.
- `GeneticAlgorithm`'s `IncreasedBlock` is added to both the combat card and its deck copy.
