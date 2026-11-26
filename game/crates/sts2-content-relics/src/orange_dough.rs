// PORT-STATUS: done
//! `OrangeDough` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/OrangeDough.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class OrangeDough : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration).ToList();
//             Flash();
//             await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OrangeDough;

hooks! { impl Hooks<RelicRef> for OrangeDough {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            let n = cx.relic_var(RelicId::OrangeDough, Var::Cards).trunc_i32().max(0) as usize;
            // MP: `GetUnlockedCards(.., CardMultiplayerConstraint)`: multiplayer-only cards in co-op.
            let pool = CardFactory::unlocked_cards_for(cx.g, CardPoolId::ColorlessCardPool);
            let cards = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, n, Stream::CombatCardGeneration);
            CardPileCmd::add_generated_cards_to_combat(cx, &cards, PileType::Hand, true, CardPilePosition::Bottom)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for OrangeDough {}
