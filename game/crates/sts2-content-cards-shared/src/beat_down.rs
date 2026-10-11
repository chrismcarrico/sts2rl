// PORT-STATUS: stub
//! `BeatDown` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BeatDown.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BeatDown : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public BeatDown()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardPile pile = PileType.Discard.GetPile(Owner);
//         IEnumerable<CardModel> enumerable = pile.Cards.Where((CardModel c) => c.Type == CardType.Attack && !c.Keywords.Contains(CardKeyword.Unplayable)).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             if (!CombatManager.Instance.IsOverOrEnding)
//             {
//                 if (item.TargetType == TargetType.AnyEnemy)
//                 {
//                     Creature target = Owner.RunState.Rng.CombatTargets.NextItem(CombatState.HittableEnemies);
//                     await CardCmd.AutoPlay(choiceContext, item, target);
//                 }
//                 else
//                 {
//                     await CardCmd.AutoPlay(choiceContext, item, null);
//                 }
//                 continue;
//             }
//             break;
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeatDown;

impl Hooks<CardUid> for BeatDown {}

impl CardBehavior for BeatDown {
    fn ported(&self) -> bool {
        false
    }
}
