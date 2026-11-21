// PORT-STATUS: done
//! `BigHat` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BigHat.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BigHat : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             IReadOnlyList<CardModel> readOnlyList = (from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//                 where c.Keywords.Contains(CardKeyword.Ethereal)
//                 select c).ToList();
//             if (readOnlyList.Count > 0)
//             {
//                 Flash();
//                 List<CardModel> cards = CardFactory.GetDistinctForCombat(Owner, readOnlyList, DynamicVars.Cards.IntValue, Owner.RunState.Rng.CombatCardGeneration).ToList();
//                 Flash();
//                 await CardPileCmd.AddGeneratedCardsToCombat(cards, PileType.Hand, Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BigHat;

hooks! { impl Hooks<RelicRef> for BigHat {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            // `c.Keywords` of a canonical card: its canonical keywords.
            let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().keywords.contains(Keywords::ETHEREAL)).collect();
            if !pool.is_empty() {
                let n = cx.relic_var(RelicId::BigHat, Var::Cards).trunc_i32().max(0) as usize;
                let cards = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, n, Stream::CombatCardGeneration);
                CardPileCmd::add_generated_cards_to_combat(cx, &cards, PileType::Hand, true, CardPilePosition::Bottom)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for BigHat {}
