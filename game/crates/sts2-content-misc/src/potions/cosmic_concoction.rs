// PORT-STATUS: done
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
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        // LAZY: the C# enumerable creates each card just before it is upgraded and added; the shuffle
        // happens once, before the first card, as it does here.
        let n = cx.potion_var(PotionId::CosmicConcoction, Var::Cards).trunc_i32().max(0) as usize;
        let pool = CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool);
        let distinct_for_combat = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, n, Stream::CombatCardGeneration);
        for item in distinct_for_combat {
            CardCmd::upgrade(cx.g, item);
            CardPileCmd::add_generated_card_to_combat(cx, item, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}
