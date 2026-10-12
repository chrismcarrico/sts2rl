# Notes: misc

All 87 classes are ported (potions, enchantments, afflictions, 7 powers). Tests: `crates/sts2/tests/pkg_misc.rs`.
Review: `port/review/content-glory-misc.md` (no findings; its "Verdicts" table confirms every item the porter had
marked as unsure, including the three C# bugs below).

## Dropped

- `Slither.TestEnergyCostOverride`, `SneckoOil.TestEnergyCostOverride`: settable only in test mode; the RNG branch is ported.
- `FoulPotion.ShowPotionVfx`, `GetFoulPotionMerchantTarget`: UI node lookup (see the deviation below).
- `Adroit.RecalculateValues`: folded into `on_play`, which reads the enchantment's `amount`. Equivalent because no
  enchantment is stackable, so `Amount` cannot change after enchanting.

## Deliberate deviations and decisions

- **`FoulPotion` room checks**: "current room is a MerchantRoom" is `run.room_type == Shop && run.event.is_none()`
  outside combat; "FakeMerchant event" is `run.event.id == EventId::FakeMerchant`. The C# `PassesCustomUsabilityCheck`
  additionally requires the merchant inventory screen to be closed (UI state with no engine counterpart); the port
  treats "in a merchant room" as usable.
- **Afflictions are almost all empty classes**, as in the C#; their effects live in the powers that apply them.
  `Clone` (enchantment) is empty too.
- **`GigantificationPower.commandToModify`** is the command's `AttackCommand::serial()` in `data[0]` (0 = null), with
  the source card in `PowerInst::card`.
- **`PerfectFit.modify_shuffle_order`** edits `Combat::shuffle_scratch`, the list a non-initial shuffle exposes
  (the class ignores the initial shuffle).
- **Panics where the C# throws**: `Inky.on_play` with a null target on a non-`AllEnemies` card; `Goopy` incrementing
  the deck version's enchantment when the deck card has none; `EntropicBrew` on a null potion.
- **`EntropicBrew`** uses the out-of-combat potion factory even in combat, as the C# does.
- **`BottledPotential`** passes a snapshot of the hand to `CardPileCmd::add_many` (the C# `Add` copies the list too).

## C# that looks like a bug (kept)

- `PotionOfBinding` reads the two vars crossed: Weak is applied with `VulnerablePower` and Vulnerable with `WeakPower`.
  Both are 1, so nothing is visible.
- `FoulPotion` in combat damages every non-pet creature, which includes the player.
- `Glam`'s `_usedThisCombat` and `EnchantmentStatus.Disabled` are never reset; they are per combat only because
  each combat card is a fresh clone of the deck card.
- `GigantificationPower.modify_damage_multiplicative` returns 3 for any powered card damage while no command is
  recorded, including a Skill, which then does not consume the power (`before_attack` requires an Attack).

## Engine differences without a visible effect (`sts2-core` vs C#)

- `CardModel.AfflictInternal` sets `Affliction.Amount`, whose setter calls `RecalculateCardValues()`. `CardCmd::afflict`
  only recalculates on the stacking path, not on first application. No effect today: `RecalculateValues` is only
  overridden by `Adroit`, which does not depend on afflictions.
- `CardCmd.Enchant` also calls `card.FinalizeUpgradeInternal()` and records a `CardsEnchanted` map-history entry for
  deck cards; `CardCmd::enchant` does neither (preview state / run history only).
