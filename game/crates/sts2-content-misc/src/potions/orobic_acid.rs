// PORT-STATUS: done
//! `OrobicAcid` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/OrobicAcid.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class OrobicAcid : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         List<CardModel> list = new List<CardModel>();
//         list.AddRange(CardFactory.GetDistinctForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Attack
//             select c, 1, Owner.RunState.Rng.CombatCardGeneration));
//         list.AddRange(CardFactory.GetDistinctForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Skill
//             select c, 1, Owner.RunState.Rng.CombatCardGeneration));
//         list.AddRange(CardFactory.GetDistinctForCombat(Owner, from c in Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.Type == CardType.Power
//             select c, 1, Owner.RunState.Rng.CombatCardGeneration));
//         foreach (CardModel item in list)
//         {
//             item.SetToFreeThisTurn();
//         }
//         await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Hand, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct OrobicAcid;

impl Hooks<PotionRef> for OrobicAcid {}

impl PotionBehavior for OrobicAcid {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let mut list: Vec<CardUid> = Vec::new();
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().ty == CardType::Attack).collect();
        list.extend(CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 1, Stream::CombatCardGeneration));
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().ty == CardType::Skill).collect();
        list.extend(CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 1, Stream::CombatCardGeneration));
        let pool: Vec<CardId> = CardFactory::character_cards(cx.g, cx.owner(_me)).into_iter().filter(|c| c.def().ty == CardType::Power).collect();
        list.extend(CardFactory::get_distinct_for_combat(cx.g, cx.owner(_me), &pool, 1, Stream::CombatCardGeneration));
        for &item in &list {
            cx.card_mut(item).set_to_free_this_turn();
        }
        CardPileCmd::add_generated_cards_to_combat(cx, &list, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(())
    }
}
