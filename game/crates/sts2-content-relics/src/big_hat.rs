// PORT-STATUS: stub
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

impl Hooks<RelicRef> for BigHat {}

impl RelicBehavior for BigHat {
    fn ported(&self) -> bool {
        false
    }
}
