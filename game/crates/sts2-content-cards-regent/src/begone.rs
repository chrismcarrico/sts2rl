// PORT-STATUS: stub
//! `Begone` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Begone.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Begone : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<MinionStrike>(IsUpgraded));
//     public Begone()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardModel cardModel = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 1), context: choiceContext, player: Owner, filter: null, source: this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardModel cardModel2 = CombatState.CreateCard<MinionStrike>(Owner);
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel2);
//             }
//             await CardCmd.Transform(cardModel, cardModel2);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Begone;

impl Hooks<CardUid> for Begone {}

impl CardBehavior for Begone {
    fn ported(&self) -> bool {
        false
    }
}
