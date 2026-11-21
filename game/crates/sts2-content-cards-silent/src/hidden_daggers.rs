// PORT-STATUS: done
//! `HiddenDaggers` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HiddenDaggers.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HiddenDaggers : CardModel
// {
//     private const string _shivKey = "Shivs";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new DynamicVar("Shivs", 2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>(IsUpgraded));
//     public HiddenDaggers()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardCmd.Discard(choiceContext, await CardSelectCmd.FromHandForDiscard(prefs: new CardSelectorPrefs(CardSelectorPrefs.DiscardSelectionPrompt, DynamicVars.Cards.IntValue), context: choiceContext, player: Owner, filter: null, source: this));
//         IEnumerable<CardModel> enumerable = await Shiv.CreateInHand(Owner, DynamicVars["Shivs"].IntValue, CombatState);
//         if (!IsUpgraded)
//         {
//             return;
//         }
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HiddenDaggers;

impl Hooks<CardUid> for HiddenDaggers {}

impl CardBehavior for HiddenDaggers {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let count = cx.card(me).var_int(Var::Cards);
        let sel = CardSelectCmd::from_hand_for_discard(cx, cx.owner(me), Prefs::discard(count), None, ModelRef::Card(me))?;
        CardCmd::discard_many(cx, &sel)?;
        let shiv_count = cx.card(me).var_int(Var::Shivs);
        let shivs = shared::shiv::create_in_hand(cx, cx.owner(me), shiv_count)?;
        if !cx.card(me).is_upgraded() {
            return Ok(());
        }
        for item in shivs {
            CardCmd::upgrade(cx.g, item);
        }

        Ok(())
    }
}
