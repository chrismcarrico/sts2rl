# Core requests: misc

Nothing is blocked. Closed: `PotionCmd::on_use_wrapper` (`FairyInABottle`), `event::foul_potion_thrown` (`FoulPotion`),
potion use outside combat (`potion::legal_potion_actions` is called from the run phases in `api.rs`).

## Open (nothing depends on them)

- **Enchantment accessors.** There is no `cx.enchantment_var(..)` / instance accessor like the ones for cards, powers,
  relics and potions; `crates/sts2-content-misc/src/helpers_misc.rs` has `enchantment_var`, `enchantment`,
  `enchantment_mut`, `potion_var_with_props` and `gain_block_potion_var`. Per-instance enchantment `DynamicVars` are not
  modelled (`EnchantInst` has `amount`, `disabled`, `state`); only `Adroit` writes one in the C# and it reads `amount` instead.
- **Generated table: `PotionId::FoulPotion.def().target` is `TargetType::Self_`.** The C# property is dynamic
  (`TargetedNoCreature` outside combat, `AllEnemies` in combat) and never `Self`. Harmless because `FoulPotion`
  overrides `PotionBehavior::target_type`; code reading `def().target` directly would get a value the C# never returns.
