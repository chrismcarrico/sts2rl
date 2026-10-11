// PORT-STATUS: stub
//! `SneckoOil` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/SneckoOil.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class SneckoOil : PotionModel
// {
//     private int _testEnergyCostOverride = -1;
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(7));
//     public int TestEnergyCostOverride
//     {
//         get
//         {
//             return _testEnergyCostOverride;
//         }
//         set
//         {
//             TestMode.AssertOn();
//             AssertMutable();
//             _testEnergyCostOverride = value;
//         }
//     }
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("6ec46f"));
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, target.Player);
//         IEnumerable<CardModel> enumerable = PileType.Hand.GetPile(target.Player).Cards.Where((CardModel c) => !c.EnergyCost.CostsX);
//         foreach (CardModel item in enumerable)
//         {
//             if (item.EnergyCost.GetWithModifiers(CostModifiers.None) >= 0)
//             {
//                 item.EnergyCost.SetThisTurnOrUntilPlayed(NextEnergyCost());
//                 NCard.FindOnTable(item)?.PlayRandomizeCostAnim();
//             }
//         }
//     }
//     private int NextEnergyCost()
//     {
//         if (TestEnergyCostOverride >= 0)
//         {
//             return TestEnergyCostOverride;
//         }
//         return Owner.RunState.Rng.CombatEnergyCosts.NextInt(4);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SneckoOil;

impl Hooks<PotionRef> for SneckoOil {}

impl PotionBehavior for SneckoOil {
    fn ported(&self) -> bool {
        false
    }
}
