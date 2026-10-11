# Notes: monsters-hive

61 files: 26 monsters (the three Decimillipede segments share the abstract `DecimillipedeSegment`, ported in
`sts2-content-monsters/src/helpers_monsters_hive.rs`), 15 powers, 20 encounters. All done, none blocked.
Tests: `crates/sts2/tests/pkg_monsters_hive.rs` (54 tests; every monster at ascension 0 and 10, every encounter
started, every power). Damage is read from `LogEvent::Damage` with a monster dealer, not from HP, so the tests do
not change when Toxic / Sandpit / Disintegration etc. are ported by their packages.

## Where things live

- Stun moves passed to `CreatureCmd.Stun(creature, move, next)` are registered by name in the monsters crate's
  `helpers_monsters_hive::register`: `"BowlbugRock.DizzyMove"`, `"Tunneler.StillDizzyMove"`,
  `"SlumberingBeetle.WakeUpMove"`.
- Monster state slots (all slot 0 unless noted): `bowlbug_rock::IS_OFF_BALANCE`, `chomper::SCREAM_FIRST`
  (encounter), `SEGMENT_STARTER_MOVE_IDX` (encounter), `knowledge_demon::CURSE_OF_KNOWLEDGE_COUNTER` and `IS_BURNT`
  (slot 1), `louse_progenitor::CURLED`, `slumbering_beetle::IS_AWAKE`, `spiny_toad::IS_SPINY`,
  `the_insatiable::HAS_LIQUIFIED`, `the_obscura::HAS_SUMMONED`, `thieving_hopper::IS_HOVERING`,
  `tough_egg::HATCHED` and `IS_HATCHED` (slot 1), `tunneler::IS_STUNNED`.
- Power slots: `SurroundedPower` `data[0]` = `Facing` (0 right, 1 left); `TenderPower` `data[0]` =
  `_cardsPlayedThisTurn`; `CurlUpPower` `card` = `Data.playedCard`.
- The powers crate repeats the monster slot numbers it writes (`helpers_monsters_hive.rs` there); see core
  request 3.

## Composed locally instead of calling another class (core requests 1-5)

- `SwipePower.Steal` in `thieving_hopper.rs` (`PowerInst::target`, `PowerInst::card`, `remove_from_deck`).
- `IChoosable.OnChosen()` of Disintegration / MindRot / Sloth / WasteAway in `knowledge_demon.rs`.
- `SlumberingBeetle.WakeUpMove` exists twice (monsters crate as the stun move, powers crate for the direct call).
- `MonsterState.GetNextState` in `flutter_power.rs`, `ForceCurrentState` in `tough_egg.rs`.

## Dropped (presentation)

- `Crusher`, `Rocket`: `AfterCurrentHpChanged`, `BeforeDeath`, `BeforeRemovedFromRoom`, the `Background` node.
- `DecimillipedeSegment*`: `SegmentAttack`, `AnimSegmentsAttack`, `AfterDeath` (phobia texture).
- `TheInsatiable.AfterDeath`, `KnowledgeDemon.BeforeRemovedFromRoom` (music), `Ovicopter.AfterAddedToRoom` /
  `BeforeRemovedFromRoom`, `ThievingHopper.BeforeRemovedFromRoom` (SFX loops), `SlumberingBeetle` sleeping VFX and
  its `Died` handler, all `SetupSkins` (the `ToughEgg` one draws from the monster's own cosmetic `Rng`, not a run stream).
- `TestMode.IsOff` blocks in `BowlbugSilk.SpitMove`, `Myte.ToxicMove`, `Tunneler.BelowMove`, `ToughEgg.AfterAddedToRoom`
  only move nodes; no gameplay difference between the branches.
- Powers: `HardToKillPower.AfterModifyingDamageAmount` (Flash), `SlumberPower.AfterRemoved` (SFX),
  `EscapeArtistPower` `StartPulsing`, `SurroundedPower.FaceDirection` beyond setting `Facing` (node flips, music),
  `PersonalHivePower` preview, `FlutterPower.StunnedMove` (empty: the default stun is used).
- Fields kept although only animators read them: `IsBurnt`, `IsSpiny`, `HasLiquified`, `HasSummoned`, `IsAwake`,
  `IsStunned`, `IsHovering`, `_hatched`.

## Unsure / worth a second look

1. `SurroundedPower.BeforeCardPlayed` / `BeforePotionUsed`: `cardPlay.Card.Owner == Owner.Player` is ported as
   "the power's owner is the player" (`is_player`), per the brief's mapping.
2. `PersonalHivePower`: `CombatState.CreateCard<Dazed>(dealer.Player)` would get a null player if a non-player,
   non-Osty creature dealt the powered attack; the port always creates the card for the player.
3. `DecimillipedeSegment.AfterAddedToRoom` uses integer arithmetic for the `decimal maxHp` loop (values are integral).
4. `SwipePower.Steal` frees the deck card (`remove_from_deck` -> `free_card`) while `StolenCard.DeckVersion` still
   points at it; `SwipePower.BeforeDeath` later re-adds exactly that `DeckVersion`. The `SwipePower` port will need
   the deck card to survive (or be re-created); nothing in this package reads it.
5. `KnowledgeDemon.ChooseCurse` creates its two option cards with `combat::create_card`; they are never put in a
   pile (as in C#) and stay registered with the combat.
6. `VitalSparkPower.AfterRemoved` returns early when the owner has already left combat (`oldOwner.CombatState ==
   null`), which is the case when the Infested Prism dies - so Tainted is only cleared when the power is removed
   from a living owner. Ported literally.
7. `TenderPower` passes `silent: true` to `PowerCmd.Apply`; the engine has no such flag (presentation).
8. `Ovicopter.LayEggsMove` with no encounter (sandbox `Monsters`) lays nothing, as `CombatState.Encounter?.Slots` is null.
9. `ToughEgg.AfterAddedToRoom`'s `IsHatched` branch is unreachable (nothing sets `IsHatched` before the egg is
   added); it is ported but untested.

## C# oddities kept

- `TheObscura`'s Wail state id is `"SAIL_MOVE"`.
- `BowlbugRock`: a fully blocked Headbutt sets `IsOffBalance` (via `ImbalancedPower`) *during* the move, and the move
  then stuns itself with `DizzyMove`; the `DIZZY_MOVE` graph state behind `POST_HEADBUTT` is therefore never reached
  in normal play.
- `CrabRagePower.AfterDeath` does not look at `wasRemovalPrevented`.
- `EscapeArtistPower` never reaches 0; the hopper escapes because its move graph ends in `ESCAPE_MOVE`.
- `HatchPower` is display only; `ToughEgg` hatches because `HATCH_MOVE` is its first move.
- `Myte` never adds `INIT_MOVE` to its state list (it is only the initial state); harmless.
