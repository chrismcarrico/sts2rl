# Core requests: ironclad

Nothing is blocked. The six blocking requests are closed (`PowerInst::cards`, `HistoryKind::BlockGained { play }` with
`CardPlay::serial`, `Creature::hp_display`, `CardInst::dec_state`, `PotionBehavior::on_use(cx, me, ..)`; the
`SelfDamage` increment is a documented write to `data[SELF_DAMAGE]` of the power).

## Open (convenience only: the class composes the behaviour from public engine functions)

- `CardModel.GeneratePlayCount(combatState, target)`: `DrumOfBattle` writes it out as
  `card::enchanted_replay_count + 1` -> `hook::modify_card_play_count` -> `hook::after_modifying_card_play_count`.
  A `card::generate_play_count(cx, card, target) -> R<i32>` does not exist.
- `DamageVar.Props` of a relic/power var: `CharonsAshes`, `CrimsonMantlePower`, `InfernoPower` search `X.def().vars`
  by hand. There is no `relic_var_def` / `power_var_def` in the core (`helpers_relics_event_b::var_props` and
  `helpers_misc::potion_var_with_props` are package-local equivalents).
- `PerfectedStrike` and `SoldiersStew` still iterate `ALL_PILES` by hand; `g.all_combat_cards()` now exists for this.
