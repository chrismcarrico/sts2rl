# Core requests: MP content pass, cards (necrobinder, regent, cards-shared)

## `mp-card-constraint-filter`: multiplayer card pools

`factory::unlocked_cards` (`CardPoolModel.GetUnlockedCards(unlockState, RunState.CardMultiplayerConstraint)`)
and `factory::filter_for_player_count` (`CardFactory.FilterForPlayerCount`) always use the single-player
constraint: they drop `MultiplayerOnly` cards even in a multiplayer run. The C# keeps them in
multiplayer (and drops `SingleplayerOnly` cards there). This affects every card generation in a
co-op game (Largesse, Discovery, CallOfTheVoid, HelloWorld, Calamity, card rewards, ...).

Request: take the game (player count) into account, e.g. `unlocked_cards(g, pool)` /
`filter_for_player_count(g, cards)`, `MultiplayerOnly` kept and `SingleplayerOnly` (if any) dropped
when `g.players.len() > 1`.

Marked `// MP-APPROX:` in `sts2-content-cards-regent/src/largesse.rs`.

## Note: `AddGeneratedCardsToCombat(cards, pile, creator, ..)` creator

`CardPileCmd::add_generated_cards_to_combat` takes `by_player: bool`, so the creating player is not
recorded (the history entry's actor is the card's owner). GlimpseBeyond (and Largesse) generate cards
owned by a teammate with `Owner` as the creator. No hook in these packages reads the creator, so
nothing is approximated; noted in case a hook needs it.

## Not done here: power, relic and potion files of these packages

The task limits this worker to the three card crates. The packages' power files
(`sts2-content-powers`), relics (`sts2-content-relics`) and potions (`sts2-content-misc`) still have
open markers and placeholders in `tools/mp_audit.py necrobinder regent cards-shared --list`. A
prepared patch for the necrobinder powers (owner filters, `PlayerId::SOLO`, `player_creature()`,
`ReattachPower.ShouldScaleInMultiplayer`) was written but not applied (edits outside the card crates
were refused).
