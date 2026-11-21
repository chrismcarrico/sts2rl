# Core requests: mp-cards-a (ironclad, silent, defect)

## Open

1. **`AfterCardGeneratedForCombat(CardModel card, Player? creator)`: pass the creator.**
   The Rust hook (`dispatch::after_card_generated_for_combat`, `Hooks::after_card_generated_for_combat`)
   only gets `by_player: bool`, not *which* player generated the card. `RocketPunch` filters
   `if (creator != Owner) return;`. Workaround (`// MP-APPROX:` in
   `sts2-content-cards-defect/src/rocket_punch.rs`): the creator is taken to be the generated
   card's owner (`by_player && card.owner == me.owner`). Wrong only when a player generates a card
   into a teammate's piles. Request: `creator: Option<PlayerId>` in place of `by_player`
   (`CardGeneratedEntry.by_player` likewise).
