// PORT-STATUS: stub
//! `VexingPuzzlebox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VexingPuzzlebox.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VexingPuzzlebox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             CardModel cardModel = CardFactory.GetDistinctForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 1, Owner.RunState.Rng.CombatCardGeneration).First();
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, player);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VexingPuzzlebox;

impl Hooks<RelicRef> for VexingPuzzlebox {}

impl RelicBehavior for VexingPuzzlebox {
    fn ported(&self) -> bool {
        false
    }
}
