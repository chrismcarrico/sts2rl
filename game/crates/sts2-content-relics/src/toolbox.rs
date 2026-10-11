// PORT-STATUS: stub
//! `Toolbox` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Toolbox.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Toolbox : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration).ToList();
//             CardModel cardModel = await CardSelectCmd.FromChooseACardScreen(choiceContext, cards, Owner);
//             if (cardModel != null)
//             {
//                 await CardPileCmd.AddGeneratedCardToCombat(cardModel, PileType.Hand, player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Toolbox;

impl Hooks<RelicRef> for Toolbox {}

impl RelicBehavior for Toolbox {
    fn ported(&self) -> bool {
        false
    }
}
