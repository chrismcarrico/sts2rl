// PORT-STATUS: stub
//! `GamePiece` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GamePiece.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity, FlashSfx
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GamePiece : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && CombatManager.Instance.IsInProgress && cardPlay.Card.Type == CardType.Power)
//         {
//             Flash();
//             await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GamePiece;

impl Hooks<RelicRef> for GamePiece {}

impl RelicBehavior for GamePiece {
    fn ported(&self) -> bool {
        false
    }
}
