// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
}
