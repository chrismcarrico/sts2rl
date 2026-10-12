# Notes: events-ancient (ancients)

This file covers the seven ancients `Darv`, `Nonupeipe`, `Orobas`, `Pael`, `Tanx`, `Tezcatara`, `Vakuu`
(`Neow` was the worked example). All seven are **done**; 18 tests in
`crates/sts2/tests/pkg_events_ancient.rs`. The other files of the package (CrystalSphere, EndlessConveyor,
FakeMerchant, TheArchitect, TinkerTime, Trial) are ported separately.

## How the ancients are written

Each `run` is the C# `GenerateInitialOptions` followed by `event::choose_ancient_relic` (every option
uses the default `RelicOption` handler: obtain the relic, `Done()`). Draws on the event's `Rng`
(`event::with_rng`) are made in the C# order:

- `Darv`: one `NextItem` per `ValidRelicSet` whose filter passes (also for one-element sets), in list
  order; `UnstableShuffle`; `NextBool`; if true, `DustyTome.SetupForPlayer` (one `PlayerRng.Rewards.NextItem`)
  at option-generation time.
- `Nonupeipe`, `Tanx`: `UnstableShuffle` of the pool (plus the conditional relic), take 3.
- `Orobas`: `NextItem(other unlocked characters)`, `NextFloat() < 0.3333333f`, `NextItem(pool 1 + gem/glass)`,
  `NextItem(pool 2)`, `NextItem(pool 3)`.
- `Pael`: `NextItem(pool 1)`, `NextItem(pool 2 doubled + Growth)`, `NextItem(pool 3 [+ Legion])`.
- `Tezcatara`: three `NextItem`s. `Vakuu`: three `UnstableShuffle`s, first of each.

## Helpers (`crates/sts2-content-events/src/helpers_events_ancient.rs`)

- `has_event_pet`: literal `Player.HasEventPet()` (pet relic, else Byrdonis Egg in the deck). Used instead
  of `run::has_event_pet`, which omits the egg (core request 1).
- `UNLOCKED_CHARACTERS`: `UnlockState.Characters` with everything unlocked = `ModelDb.AllCharacters` in its
  order (Ironclad, Silent, Regent, Necrobinder, Defect). `CharacterId::ALL` is alphabetical and contains
  `Deprived` / `RandomCharacter`, so it cannot be used (core request 2).
- Pre-configured relics (slot constants repeated from the relics crate, with comments):
  `dusty_tome_setup_for_player` (`ANCIENT_CARD` = card id + 1), `sea_glass_for` (`CHARACTER_ID` = character
  id + 1), `touch_of_orobas_setup_for_player` (`STARTER_RELIC`, `UPGRADED_RELIC` = relic id + 1),
  `archaic_tooth_setup_for_player` (bool only; that relic keeps no slots).
- `TRANSCENDENCE_UPGRADES`: copy of `ArchaicTooth.TranscendenceUpgrades`.

## Dropped (presentation)

- Dialogue sets (`DefineDialogues`, `AnyCharacterDialogueBlacklist`), `ButtonColor` / `DialogueColor` /
  `EventButtonColor`, sfx constants, `AllPossibleOptions` (debug option and run-history only),
  `Orobas.SeaGlassOptions` (only used by `AllPossibleOptions`).
- `Vakuu`: `.ThatDecreasesMaxHp(9m)` on the Distinguished Cape option (`ThatWillKillPlayerIf`: the button
  flashes red; the loss itself is the relic's `AfterObtained`).

## Unsure / deliberate simplifications

- `Vakuu.CalculateVars`: `Visits` = `SaveManager.Progress.AncientStats[Id].GetVisitsAs(character) + 1`.
  There is no progress save in the simulator, so the var is always 1. It is only read by text.
- `Darv`: `!owner.RunState.Modifiers.Any(m => m.ClearsPlayerDeck)` is taken as always true (a run has no
  modifiers, as in `Neow`).
- `Orobas`: `Owner.UnlockState.Characters` assumes every character is unlocked (the engine assumes the same
  for cards and relics). With fewer characters unlocked the first `NextItem` would pick from a shorter
  list (same number of draws unless only the player's own character is unlocked).
- `Orobas` / `ArchaicTooth.SetupForPlayer`: the C# also creates the transformed card at option-generation
  time (`RunState.CreateCard`, plus `CardCmd.Upgrade` / `CardCmd.Enchant` on it) to fill the relic's
  `StarterCard` / `AncientCard` description fields. That orphan card is never added to a pile and draws no
  RNG; the Rust port does not create it (the relic's port recomputes both cards when obtained, as the C#
  `AfterObtained` does). Only card-uid numbering could differ.
- `Orobas`: when neither Touch of Orobas nor Archaic Tooth can be set up the third option is the locked
  `OROBAS.pages.INITIAL.options.OPTION_POOL_3_LOCKED` (shown, not selectable); `NextItem` still draws on the
  one-element list.
- `Pael`: `list.AddRange(list)` doubles Wing/Claw/Tooth before Growth is added (ported as is).
- `Tezcatara`: the Nutritious Soup condition is "a card with the Strike tag and Basic rarity"
  (`Tags::STRIKE` and `rarity() == Basic`), not "a starter Strike of this character".

## Things that look off elsewhere

- `sts2_core::run::has_event_pet` ignores `ByrdonisEgg` in the deck (C# `Player.HasEventPet`). See core
  request 1; any relic/event using the engine function is wrong for a player holding the egg.
- `ReplaceNullOptions` (`EventModel`) is not modelled by the framework; no ancient here can produce a null
  option (every `NextItem` list is non-empty), so nothing depends on it.
