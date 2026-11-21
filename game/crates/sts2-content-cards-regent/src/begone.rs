// PORT-STATUS: done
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
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::transform(1), None, ModelRef::Card(me))?;
        if let Some(&card_model) = sel.first() {
            let card_model2 = combat::create_card(cx.g, cx.owner(me), CardId::MinionStrike);
            if cx.card(me).is_upgraded() {
                CardCmd::upgrade(cx.g, card_model2);
            }
            CardCmd::transform(cx, card_model, card_model2)?;
        }
        Ok(())
    }
}
