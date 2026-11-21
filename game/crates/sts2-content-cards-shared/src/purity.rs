// PORT-STATUS: done
//! `Purity` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Purity.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Purity : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Retain,
//         CardKeyword.Exhaust
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public Purity()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         foreach (CardModel item in await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, 0, DynamicVars.Cards.IntValue), context: choiceContext, player: Owner, filter: null, source: this))
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Purity;

impl Hooks<CardUid> for Purity {}

impl CardBehavior for Purity {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let max = cx.card(me).var_int(Var::Cards);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::range(Prompt::Source, 0, max), None, ModelRef::Card(me))?;
        for item in sel {
            CardCmd::exhaust(cx, item, false)?;
        }
        Ok(())
    }
}
