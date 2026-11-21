// PORT-STATUS: done
//! `DecisionsDecisions` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DecisionsDecisions.cs`
//
// Other overrides: CanonicalStarCost, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DecisionsDecisions : CardModel
// {
//     public override int CanonicalStarCost => 6;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(3),
//         new RepeatVar(3)
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public DecisionsDecisions()
//         : base(0, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.IntValue, Owner);
//         CardSelectorPrefs prefs = new CardSelectorPrefs(SelectionScreenPrompt, 1)
//         {
//             PretendCardsCanBePlayed = true
//         };
//         CardModel card = (await CardSelectCmd.FromHand(choiceContext, Owner, prefs, (CardModel c) => c.Type == CardType.Skill && !c.Keywords.Contains(CardKeyword.Unplayable), this)).FirstOrDefault();
//         if (card != null)
//         {
//             for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//             {
//                 await CardCmd.AutoPlay(choiceContext, card, null);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DecisionsDecisions;

impl Hooks<CardUid> for DecisionsDecisions {}

impl CardBehavior for DecisionsDecisions {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(cx.card(me).var_int(Var::Cards)), false)?;
        // DROPPED: `PretendCardsCanBePlayed` only changes how the selectable cards are drawn.
        let filter = |g: &Game, c: CardUid| g.card(c).ty() == CardType::Skill && !card::has_keyword(g, c, Keywords::UNPLAYABLE);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), Some(&filter), ModelRef::Card(me))?;
        if let Some(&c) = sel.first() {
            let mut i = 0;
            while i < cx.card(me).var_int(Var::Repeat) {
                CardCmd::auto_play(cx, c, None, AutoPlayType::Default, false)?;
                i += 1;
            }
        }
        Ok(())
    }
}
