// PORT-STATUS: done
//! `Crossbow` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Crossbow.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Crossbow : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return;
//         }
//         IReadOnlyList<CardModel> readOnlyList = (from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c).ToList();
//         if (readOnlyList.Count == 0)
//         {
//             return;
//         }
//         Flash();
//         List<CardModel> list = CardFactory.GetDistinctForCombat(Owner, readOnlyList, 1, Owner.RunState.Rng.CombatCardGeneration).ToList();
//         foreach (CardModel item in list)
//         {
//             item.SetToFreeThisTurn();
//         }
//         await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Hand, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Crossbow;

hooks! { impl Hooks<RelicRef> for Crossbow {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(_me)) {
            return Ok(());
        }
        let attacks: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().ty == CardType::Attack).collect();
        if attacks.is_empty() {
            return Ok(());
        }
        let list = CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &attacks, 1, Stream::CombatCardGeneration);
        for &item in &list {
            cx.card_mut(item).set_to_free_this_turn();
        }
        CardPileCmd::add_generated_cards_to_combat(cx, &list, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}}

impl RelicBehavior for Crossbow {}
