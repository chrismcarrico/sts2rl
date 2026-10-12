# Notes: cards-shared

All 166 classes are ported. Tests: `crates/sts2/tests/pkg_cards_shared.rs`. Review: `port/review/content-cards-shared.md`.

## Slots other packages read or write

| Class | Slot | Meaning |
|---|---|---|
| `MadScience` | `state[TINKER_TIME_TYPE]`, `state[TINKER_TIME_RIDER]` (constants in `sts2_core::shared::mad_science`) | `TinkerTimeType` (`CardType` discriminant), `TinkerTimeRider` (`RiderEffect` discriminant); written by the `TinkerTime` event; `card_type`, `target_type`, `gains_block` and `on_play` follow them |
| `Guilty` | `state[COMBATS_SEEN]` | `CombatsSeen`; the `Combats` var is `5 - CombatsSeen` |
| `SpoilsMap` | `state[SPOILS_ACT_INDEX]`, `state[HAS_SPOILS_COORD..=SPOILS_COORD_ROW]` | `SpoilsActIndex`, `SpoilsCoord` |
| `SovereignBlade` | `dec_state`, `state[HAS_CURRENT_DAMAGE]` | `_currentDamage` once `AddDamage` has run (its initialiser is 10, hence the flag) |
| `Maul` | `dec_state` | `_extraDamageFromMaulPlays` |
| `TheBombPower` | `data[DAMAGE_DELTA]` | instance `Damage` var minus the canonical value (`SetDamage`, written by `TheBomb`) |
| `ToricToughnessPower` | `dec` | instance `Block` var (`SetBlock`, written by `ToricToughness`) |
| `PanachePower` | `data[ALREADY_APPLIED]`, `data[CARDS_LEFT_DELTA]` | `Data.alreadyApplied`, `CardsLeft` var minus 5 |
| `AutomationPower` | `data[CARDS_LEFT_DELTA]` | `Data.cardsLeft` as a delta |
| `SlothPower` | `data[CARDS_PLAYED_THIS_TURN]` | `_cardsPlayedThisTurn` |
| `CalamityPower` | `cards` | `Data.amountsForPlayedCards` |
| `InterceptPower` | `data[0..4]` | `Data.coveredCreatures` as a bit set over creature handles (set by `CoveredPower.after_applied`, which asserts the handle is < 128); the C# list is only used through `Contains` and `Count`. Multiplayer only |

## Dropped (presentation or test scaffolding)

- `SovereignBlade.AfterCardChangedPiles`, `CreatedThroughForge`, `AfterCloned` (forge VFX only); `on_created_through_forge` is an empty override.
- `FastenPower.AfterModifyingBlockAmount`, `MindRotPower.AfterModifyingHandDraw`,
  `NostalgiaPower.AfterModifyingCardPlayResultPileOrPosition`: only `Flash()`.
- `CoveredPower` / `KnockdownPower` `Applier` string var, `InterceptPower` `Covering` string var (player names in the description).
- `Discovery._mockSelectedCard`, `Splash._mockGeneratedCard` (test injection).
- `SpoilsMap.OnQuestComplete`: `PlayerCmd.CompleteQuest(this)` (run-history bookkeeping only).

## TestMode

- `RollingBoulderPower`: test branch, as listed in `port/testmode_decisions.md` (one batched damage command).

## Deliberate deviations and decisions

- **Null dereferences the port skips**: `TheBomb` skips `SetDamage` when `PowerCmd::apply_self` returns `None` (combat ending),
  where the C# dereferences the result unconditionally. `EntropyPower` skips a selected card when the combat is ending.
  `Alchemize` panics (`expect`) on a null potion, as the C# `.ToMutable()` would throw.
- **`EntropyPower`** still writes `TransformToRandom` out (`hook::is_ending`, `CardFactory::create_random_card_for_transform`,
  `CardCmd::transform`) instead of calling `CardCmd::transform_to_random`.
- **`SpoilsMap.SpoilsCoord`** has no `[SavedProperty]` in the C# (it is recomputed on load through
  `ModifyGeneratedMapLate`); here it lives in the card's `state`, which the review found equivalent. `MapPoint::quests` holds card ids, so two Spoils Maps push two markers and each removal pops one.
- **Multiplayer-only cards and powers** are ported literally. In single player `teammates_of(owner)` filtered to players is just
  the owner (`HuddleUp` draws for the owner once); `BelieveInYou` gives its energy to the owner.
- **`MadScience`** with `TinkerTimeType == None` (a card the event never configured) panics on play, as the C# throws
  `ArgumentOutOfRangeException`. The Chaos rider uses `CardPileCmd::add_to`, not `add_generated_card_to_combat`, as in the C#.
- **`Shiv` / `SovereignBlade` `IsMutable && Owner != null`** guards are `g.in_combat()`.
- **`Rend`**: `ITemporaryPower` is tested as `def().base != PowerBase::None`.
- **`Guilty`**: only the deck copy counts (`pile == Deck`); a combat copy receives the hook too and ignores it.
- **`LanternKey`**: no pile check, as in the C#.
- **`Normality`** counts `card_plays_started` this turn, so auto-played cards count as well.
- **`Enthralled`** blocks every other manual play while it is in hand; auto-plays pass (`auto_play_type != None`).
- **`HiddenGem`**: the decompiled `(uint)(type - 5) <= 1u` / `(uint)(type - 1) <= 2u` are "Curse or Quest" / "Attack, Skill or Power".

## C# oddities kept as they are

- `FastenPower` also adds its block to powered block that has no card source (only a non-Defend card source is excluded).
- `NoBlockPower` zeroes only powered block that has a card source; relic/power block still lands.
- `CalamityPower` remembers `Amount` per played card but generates the current `Amount` of cards.
- `PanachePower`: the first card finished after it is applied (the `Panache` play itself) only arms it (`ALREADY_APPLIED`).
- `Maul` buffs every Maul in every pile, itself included, after its own two hits.
- `Restlessness`' "only card in hand" is evaluated while it is already in the Play pile, i.e. the hand must be empty.
- `Catastrophe` re-rolls from the whole draw pile only when no playable card is left.
- `Doubt` sets `skip_next_duration_tick` when the player had no Weak before.
- `TheGambitPower` removes itself before killing its owner.
