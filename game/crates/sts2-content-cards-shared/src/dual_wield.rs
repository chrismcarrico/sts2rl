// PORT-STATUS: stub
//! `DualWield` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DualWield.cs`
//
// Other overrides: VisualCardPool, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DualWield : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<IroncladCardPool>();
//     public DualWield()
//         : base(1, CardType.Skill, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel selection = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 1), context: choiceContext, player: Owner, filter: (CardModel c) =>
//         {
//             CardType type = c.Type;
//             return (type == CardType.Attack || type == CardType.Power) ? true : false;
//         }, source: this)).FirstOrDefault();
//         if (selection != null)
//         {
//             for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//             {
//                 CardModel card = selection.CreateClone();
//                 await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Hand, Owner);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DualWield;

impl Hooks<CardUid> for DualWield {}

impl CardBehavior for DualWield {
    fn ported(&self) -> bool {
        false
    }
}
