// PORT-STATUS: done
//! `Glimmer` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Glimmer.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Glimmer : CardModel
// {
//     private const string _putBackKey = "PutBack";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new DynamicVar("PutBack", 1m)
//     });
//     public Glimmer()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         CardModel[] array = (await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, DynamicVars["PutBack"].IntValue), context: choiceContext, player: Owner, filter: null, source: this)).ToArray();
//         if (array.Length != 0)
//         {
//             await CardPileCmd.Add(array, PileType.Draw, CardPilePosition.Top);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Glimmer;

impl Hooks<CardUid> for Glimmer {}

impl CardBehavior for Glimmer {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        let array = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(cx.card(me).var_int(Var::PutBack)), None, ModelRef::Card(me))?;
        if !array.is_empty() {
            CardPileCmd::add_many(cx, &array, PileType::Draw, CardPilePosition::Top, None)?;
        }
        Ok(())
    }
}
