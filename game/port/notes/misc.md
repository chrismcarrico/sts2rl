# Notes: misc

87 files: **85 done, 2 blocked** (`FairyInABottle`, `FoulPotion`), 0 stubs. 95 tests in
`crates/sts2/tests/pkg_misc.rs`. Core requests in `port/core_requests/misc.md`.

- Potions: 48 ported here (2 of them blocked), on top of the 15 already done.
- Enchantments: 22. Afflictions: 7. Powers: 7 (`Clarity`, `Demise`, `Duplication`, `Gigantification`,
  `Radiance`, `Regen`, `Tainted`).

## Blocked

- `FairyInABottle`: needs `PotionModel.OnUseWrapper` for a held potion (`potion-on-use-wrapper`). The wrapper's
  steps are written out in the file, so the revive works and is tested; see the request.
- `FoulPotion`: the FakeMerchant branch needs `FakeMerchant.FoulPotionThrown` (`fake-merchant-foul-potion-thrown`).
  Combat and merchant-room branches are live and tested.

## Dropped

- `Slither.TestEnergyCostOverride`, `SneckoOil.TestEnergyCostOverride`: settable only in test mode; the
  non-test branch (`Rng.CombatEnergyCosts.NextInt(4)`) is ported.
- `FoulPotion.ShowPotionVfx`, `GetFoulPotionMerchantTarget`: UI node lookup. The one gameplay fact inside
  (inventory screen not open) has no engine counterpart; see core request 3.
- `HasExtraCardText`, `ShowAmount`, `IsStackable`, hover tips, `Flash()`, splash/smoke VFX, `Cmd.CustomScaledWait`.
- `Adroit.RecalculateValues`: folded into `on_play` (reads `amount`). Equivalent because no enchantment is
  stackable, so `Amount` cannot change without `RecalculateValues` running.
- `ShacklingPotion`'s empty `foreach` over hittable enemies (its body was VFX only).

## Places I am unsure about

- **Afflictions are almost all empty classes** (`Bound`, `Entangled`, `Galvanized`, `Ringing`, `Smog`; `Tainted`
  only restricts the card type; `Hexed` has one hook). Their effects live in the powers that apply them
  (`ChainsOfBindingPower`, `TangledPower`, `GalvanicPower`, `RingingPower`, `SmoggyPower`, `VitalSparkPower`,
  `HexPower`), which belong to other packages. The tests here cover application, stacking rules, the type
  filter and that the card still plays; they cannot cover the gameplay effect.
- **`Clone` (enchantment)** is an empty class too; nothing in this package gives it behaviour.
- **`GigantificationPower.commandToModify`** is an `AttackCommand` reference. Kept the way `VigorPower` does it
  (flag + source card + nesting depth). Unlike Vigor the slot is cleared in `AfterAttack`, so a stack of 2
  covers two attacks (tested). If the power is applied while an attack is executing, the depth counter starts
  one low; comparisons are relative so later attacks still match, but that path is untested.
- **`GigantificationPower.ModifyDamageMultiplicative`** returns 3 for *any* powered card damage while no command is
  recorded, including a Skill that deals powered damage, which then does not consume the power (`BeforeAttack`
  requires `CardType.Attack`). Ported literally.
- **`Inky.OnPlay` with a null target**: for a card that is not `AllEnemies` the C# builds a one-element list
  holding `cardPlay.Target`; if that is null `PowerCmd.Apply` throws (unless combat is ending). The port panics
  in the same case. `Inky` has no `CanEnchantCardType`, so a `Self` card could carry it; in practice only
  `BladeOfInk` applies it.
- **`Goopy.AfterCardPlayed`**: `Card.DeckVersion.Enchantment.Amount++` throws in C# if the deck card is not
  enchanted (a Goopy applied only to the combat copy). The port panics there too (`expect`).
- **`PerfectFit.ModifyShuffleOrder`**: the hook has no `cards` argument. For a non-initial shuffle the list is
  `Combat::shuffle_scratch` (that is what `CardPileCmd::shuffle` exposes); the port edits that. The class ignores
  the initial shuffle, so the other case does not arise here.
- **`Imbued`** reads `cx.combat().turn_number` for `player.PlayerCombatState.TurnNumber` (per the brief).
- **`FoulPotion` room checks**: "current room is a MerchantRoom" is `run.room_type == Shop && run.event.is_none()`
  outside combat; "FakeMerchant event" is `run.event.id == EventId::FakeMerchant`. Both are my reading of the
  run state, tested only by setting those fields by hand.
- **`EntropicBrew`**: `CreateRandomPotionOutOfCombat(...).ToMutable()` throws in C# when no potion of the rolled
  rarity is left; the port panics (`expect`). It uses the out-of-combat factory even in combat, as the C# does,
  so it can produce potions that normally cannot be generated in combat.
- **`BottledPotential`** passes a snapshot of the hand to `CardPileCmd::add_many`; the C# passes the live list.
  I assumed `CardPileCmd.Add` copies it before moving cards.
- **`TaintedPower`** is applied by nothing in this package; tested with a directly applied power.

## C# that looks like a bug (kept)

- `PotionOfBinding` reads the two vars crossed: Weak is applied with `DynamicVars["VulnerablePower"]` and
  Vulnerable with `DynamicVars["WeakPower"]`. Both are 1, so nothing is visible.
- `FoulPotion` in combat damages `CombatState.Creatures.Where(c => !c.IsPet)`, which includes the player.
- `Glam`'s `_usedThisCombat` and `EnchantmentStatus.Disabled` are never reset; they are per combat only because
  each combat card is a fresh clone of the deck card.

## Engine observations (sts2-core vs C#)

- `CardModel.AfflictInternal` sets `Affliction.Amount`, whose setter calls
  `PlayerCombatState.RecalculateCardValues()`. `CardCmd::afflict` only recalculates on the stacking path, not on
  first application. No visible effect today (`RecalculateValues` is only overridden by `Adroit`).
- `CardCmd.Enchant` also calls `card.FinalizeUpgradeInternal()` and records a `CardsEnchanted` map-history
  entry for deck cards; `CardCmd::enchant` does neither (preview state / run history only).
- Potion use outside combat is not reachable (core request 3).
- Otherwise the enchantment/affliction plumbing matched what I checked: `CanEnchant`/`CanAfflict`, the
  `OnPlay` order (card, enchantment, affliction), listener order (card, affliction, enchantment), enchant
  additive-then-multiplicative in `ModifyDamage`/`ModifyBlock`, `DowngradeInternal` re-running `ModifyCard`,
  enchantment state surviving `clone_card`, `ShouldStartAtBottomOfDrawPile`.

## Brief gaps

- No worked example or mapping rows for enchantments/afflictions: where instance fields live
  (`EnchantInst::state`, `disabled` for `EnchantmentStatus`), how to read enchantment vars, and that
  `EnchantmentBehavior::can_enchant` is only the *extra* condition (the base checks are in `CardCmd::can_enchant`).
- `modify_shuffle_order` is described as "mutates the draw pile order in place", but for a non-initial shuffle
  the list is `Combat::shuffle_scratch`.
- `Usage.Automatic` potions and `OnUseWrapper` are not mentioned in the Potions section.
