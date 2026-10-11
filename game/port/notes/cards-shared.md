# Notes: cards-shared

166 files: 164 done, 2 blocked (see `port/core_requests/cards-shared.md`). Tests: `crates/sts2/tests/pkg_cards_shared.rs`
(124 tests; they import `sts2_content_cards_shared` directly where a slot constant or a free function is needed).

## Blocked (partial behaviour is live; `ported()` still returns false)

| File | Missing | What it does meanwhile |
|---|---|---|
| `mad_science.rs` | dynamic `Type` (`Type => TinkerTimeType`) | plays its Attack/Skill/Power effect and rider from `state[0]`/`state[1]`; `TargetType` and `GainsBlock` follow the slot; the engine still sees an Attack |
| `spoils_map.rs` | `SpoilsActMap` generator; the treasure-room quest hook | marks the first Treasure point of the (standard) act-2 map with the quest and clears it on removal; `on_quest_complete` exists and is tested but nothing calls it |

## Slots other packages read or write

| Class | Slot | Meaning |
|---|---|---|
| `MadScience` | `state[TINKER_TIME_TYPE]`, `state[TINKER_TIME_RIDER]` | `TinkerTimeType` (`CardType` discriminant), `TinkerTimeRider` (`RIDER_*`); written by the `TinkerTime` event |
| `Wither` | `state[FAKE_UPGRADE_LEVEL]`, `Damage` var | `FakeUpgrade()`: `+1` and `Damage += 3` (`wither::fake_upgrade` shows the two writes) |
| `Guilty` | `state[COMBATS_SEEN]` | `CombatsSeen`; the `Combats` var is `5 - CombatsSeen` |
| `SpoilsMap` | `state[SPOILS_ACT_INDEX]`, `state[HAS_SPOILS_COORD..=SPOILS_COORD_ROW]` | `SpoilsActIndex`, `SpoilsCoord` |
| `SovereignBlade` | `dec_state`, `state[HAS_CURRENT_DAMAGE]` | `_currentDamage` once `AddDamage` has run (10 before) |
| `Maul` | `dec_state` | `_extraDamageFromMaulPlays` |
| `Regret` | `state[0]` | `_cardsInHand` |
| `TheBombPower` | `data[DAMAGE_DELTA]` | instance `Damage` var minus the canonical 40 (`SetDamage`, written by `TheBomb`) |
| `ToricToughnessPower` | `data[BLOCK_X10000]` | instance `Block` var in 1/10000ths (`SetBlock`, written by `ToricToughness`) |
| `PanachePower` | `data[ALREADY_APPLIED]`, `data[CARDS_LEFT_DELTA]` | `Data.alreadyApplied`, `CardsLeft` var minus 5 |
| `AutomationPower` | `data[CARDS_LEFT_DELTA]` | `Data.cardsLeft` minus its initial 10 |
| `SlothPower` | `data[CARDS_PLAYED_THIS_TURN]` | `_cardsPlayedThisTurn` |
| `CalamityPower` | `cards` | `Data.amountsForPlayedCards` |
| `InterceptPower` | `data[0..4]` | `Data.coveredCreatures` as a bit set over creature handles (set by `CoveredPower.AfterApplied`) |
| `BeaconOfHopePower` | `data[0]` | `_hasAlreadyBeenGivenBlock` |

## Dropped (presentation or test scaffolding)

- `SovereignBlade.AfterCardChangedPiles` (`// DROPPED(AfterCardChangedPiles)`): forge VFX and VFX-node removal only.
  With it go `CreatedThroughForge` (read only there), `AfterCloned` (resets it), `AfterTransformedFrom`, `GetVfxNode`.
  `on_created_through_forge` is therefore an empty override. `SetRepeats` has no callers anywhere in the C#, so
  `_currentRepeats` is never anything but 1 and is not stored.
- `FastenPower.AfterModifyingBlockAmount`, `MindRotPower.AfterModifyingHandDraw`,
  `NostalgiaPower.AfterModifyingCardPlayResultPileOrPosition`: only `Flash()`.
  (`ReboundPower.AfterModifyingCardPlayResultPileOrPosition` decrements the power and is ported.)
- `CoveredPower` / `KnockdownPower` `Applier` string var, `InterceptPower` `Covering` string var (player names in the description).
  `KnockdownPower.AfterApplied` does nothing else and is dropped; `CoveredPower.AfterApplied` is ported.
- `Discovery._mockSelectedCard`, `Splash._mockGeneratedCard`, `MadScience._mockedChaosCard` (test injection).
- `MadScience` portrait paths and `AddExtraArgsToDescription`; `Wither.Title`; `FranticEscape` hover tips.
- `SpoilsMap.OnQuestComplete`: `PlayerCmd.CompleteQuest(this)` (map-point history only).
- `ShouldGlowGold/Red`, VFX/SFX, `Cmd.Wait`, attacker animations (`ByrdSwoop`'s `GetPet<Byrdpip>()` only picks the animating creature).

## TestMode

- `RollingBoulderPower`: test branch, as listed in `port/testmode_decisions.md` (one batched `CreatureCmd.Damage`).
- `HandOfGreed`: the `TestMode.IsOff` block only reads a node position for a coin VFX; dropped.

## Decisions and places I was unsure

- **Multiplayer-only cards** (`BeaconOfHope`, `BelieveInYou`, `Coordinate`, `GangUp`, `HuddleUp`, `Intercept`, `Knockdown`,
  `Lift`, `Mimic`, `Rally`, `TagTeam`) and the powers only they apply (`BeaconOfHopePower`, `CoveredPower`, `InterceptPower`,
  `KnockdownPower`, `TagTeamPower`) are ported literally (all were cheap). They are not in the unlocked pool (test). In single
  player `GetTeammatesOf(owner).Where(IsPlayer)` is just the owner, so `HuddleUp`/`Rally` act on the owner and
  `BeaconOfHopePower` never shares block. `BelieveInYou` gives the energy to "the target's player", which can only be the owner.
- **`player == Owner.Player` / `card.Owner == Owner.Player` in powers**: `creature(me.owner).is_player`;
  `card.Owner.Creature == Owner`: `player_creature() == me.owner` (same convention as the other packages).
- **`InterceptPower.Data.coveredCreatures`**: a `List<Creature>` used only through `Contains` and `Count`; kept as a 128-bit set
  over creature handles in `data` (asserts the handle is < 128). Multiplayer only.
- **`ToricToughnessPower` block**: fixed point, 4 decimals (core request `power-decimal-slot`). Exact for anything the current
  block modifiers produce (multiples of 0.25); the block is re-granted as `Unpowered`, so it is truncated when it lands, as in C#.
- **`SovereignBlade._currentDamage`**: `dec_state` plus a "has been written" flag, because its initialiser is 10, not 0.
  `AfterDowngraded` restores `Damage` from it (or 10 if never forged). Clones copy both, like the C# field copy.
- **`EntropyPower`**: `CardCmd.TransformToRandom` is composed in the power (core request `transform-to-random`). If the combat
  is ending, C#'s `.First()` on the empty result would throw; here that card is skipped.
- **`Alchemize`**: `PotionFactory.CreateRandomPotionInCombat(..).ToMutable()` would throw on a null potion; `expect` here.
  It cannot be null with the current potion pools (every rarity has an in-combat potion).
- **`TheBomb`**: C# dereferences `PowerCmd.Apply`'s result unconditionally (`.SetDamage`); here a `None` (combat ending) is skipped.
- **`Splash`**: `UnlockState.CharacterCardPools` is hard-coded as the five characters in `ModelDb.AllCharacters` order, all
  unlocked (core request `unlock-state-character-pools`). The order matters: the pool is shuffled as one list.
- **`Rend`**: `TypeForCurrentAmount` is written out in the card (a Counter power that allows negatives is a Debuff below 0; a
  Debuff that does not allow negatives is a Buff below 0). `ITemporaryPower` is `def().base != PowerBase::None`.
- **`Omnislice`**: `AttackContext` composed as in `EchoingSlash` (`before_attack`, hits added by hand, `after_attack`).
  The splash list is `GetTeammatesOf(receiver).Except(target).Where(IsHittable)`, where `receiver` is whoever actually took
  the first hit.
- **`SpoilsMap.SpoilsCoord`** is not a `[SavedProperty]` in C# (it is lost on save/load); here it lives in the card's state and
  survives a `Sim` save. `MapPoint.Quests` holds card ids, so two Spoils Maps push two markers and each removal pops one.
- **`Guilty`**: only the deck copy counts (`Pile.Type == Deck`); the combat copy receives the hook too and ignores it.
- **`LanternKey`**: no pile check in C#; it works from the deck because only deck cards listen to run-level hooks.
- **`Normality`**: `CalculatedCards` (`3 - min(3, cards played this turn)`) is description-only but ported (`calc_multiplier`).
  `ShouldPlay` counts `CardPlaysStarted` this turn, so auto-played cards count as well.
- **`Enthralled`** blocks every other manual play while it is in hand, including by cards it could not otherwise affect;
  auto-plays pass (`autoPlayType != None`).
- **`HiddenGem`**: the decompiled `(uint)(type - 5) <= 1u` / `(uint)(type - 1) <= 2u` are "Curse or Quest" / "Attack, Skill or Power".
- **`MadScience`** with `TinkerTimeType == None` (a card the event never configured) panics on play, as the C# throws
  `ArgumentOutOfRangeException`. The Chaos rider uses `CardPileCmd.Add`, not `AddGeneratedCardToCombat`, as in C#.
- **`Shiv` / `SovereignBlade` `IsMutable && Owner != null`** guards: `g.in_combat()`.
- **`KnowledgeDemon.IChoosable` cards** (`Disintegration`, `MindRot`, `Sloth`, `WasteAway`): no `OnPlay`; `OnChosen` is a free
  function in each file (core request `ichoosable-on-chosen`).
- **`Shiv.CreateInHand` / `Soul.CreateInHand`** are not in this package's helpers: nothing here calls them (the Silent package
  carries its own copy of the Shiv one).

## C# oddities kept as they are

- `FastenPower` adds its block to powered block that has **no** card source (the `cardSource != null &&` guard), not only to Defends.
- `NoBlockPower` zeroes only powered block that has a card source; relic/power block still lands.
- `CalamityPower` remembers `Amount` per played card but generates the *current* `Amount` of cards.
- `PanachePower`: the first card finished after it is applied (the `Panache` play itself) only arms it (`alreadyApplied`).
- `Maul` buffs every Maul in every pile, itself included, after its own two hits.
- `Restlessness`' "only card in hand" is evaluated while it is already in the Play pile, i.e. the hand must be empty.
- `Catastrophe` re-rolls from the whole draw pile only when no playable card is left; an unplayable card is then "auto-played"
  (it just moves to its result pile).
- `Debris` overrides `OnPlay` with an empty body; `SporeMind` and `Toxic` do not override it at all. All three just exhaust.
- `Doubt` / `Shame` set `SkipNextDurationTick` when the player had no such debuff; `PowerCmd.Apply` already does that for any
  debuff newly applied to the player side, so the line only matters if that engine rule changes.
- `TheGambitPower` removes itself before killing its owner.
