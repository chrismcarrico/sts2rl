// PORT-STATUS: stub
//! `CosmicConcoction` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/CosmicConcoction.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class CosmicConcoction : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         IEnumerable<CardModel> distinctForCombat = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration);
//         foreach (CardModel item in distinctForCombat)
//         {
//             CardCmd.Upgrade(item);
//             await CardPileCmd.AddGeneratedCardToCombat(item, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CosmicConcoction;

impl Hooks<PotionRef> for CosmicConcoction {}

impl PotionBehavior for CosmicConcoction {
    fn ported(&self) -> bool {
        false
    }
}
