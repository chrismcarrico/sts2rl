// PORT-STATUS: done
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

// DROPPED: TestEnergyCostOverride: only settable in test mode; `NextEnergyCost()` always takes the RNG branch.

impl Hooks<PotionRef> for SneckoOil {}

impl PotionBehavior for SneckoOil {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        // MP: `target.Player` (an AnyPlayer potion can be thrown to a teammate).
        let tp = cx.player_of(target).expect("AnyPlayer potion target is a player");
        CardPileCmd::draw(cx, tp, cx.potion_var(PotionId::SneckoOil, Var::Cards), false)?;
        // LAZY: the `Where` over the hand is enumerated here, after the draw; setting a cost does not change the hand.
        let enumerable: Vec<CardUid> = cx.pc(tp).hand.iter().copied().filter(|c| !cx.card(*c).cost.costs_x).collect();
        for item in enumerable {
            if card::cost_with_modifiers(cx.g, item, false, false) >= 0 {
                // NextEnergyCost()
                let cost = cx.rng(Stream::CombatEnergyCosts).next_int(4);
                cx.card_mut(item).cost.set_this_turn_or_until_played(cost, false);
            }
        }
        Ok(())
    }
}
