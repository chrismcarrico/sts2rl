// PORT-STATUS: stub
//! `Guards` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Guards.cs`
//
// Other overrides: CanonicalKeywords, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Guards : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<MinionSacrifice>(IsUpgraded));
//     public Guards()
//         : base(2, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         List<CardModel> list = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 0, 999999999), context: choiceContext, player: Owner, filter: null, source: this)).ToList();
//         foreach (CardModel item in list)
//         {
//             CardModel cardModel = CombatState.CreateCard<MinionSacrifice>(Owner);
//             if (IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//             await CardCmd.Transform(item, cardModel);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Guards;

impl Hooks<CardUid> for Guards {}

impl CardBehavior for Guards {
    fn ported(&self) -> bool {
        false
    }
}
