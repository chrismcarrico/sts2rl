// PORT-STATUS: done
//! `SculptingStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SculptingStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SculptingStrike : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(9m, ValueProp.Move));
//     public SculptingStrike()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         CardModel cardModel = (await CardSelectCmd.FromHand(choiceContext, Owner, new CardSelectorPrefs(SelectionScreenPrompt, 1), (CardModel c) => !c.GetKeywordsWithSources(KeywordSources.Local).Contains(CardKeyword.Ethereal), this)).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.ApplyKeyword(cardModel, CardKeyword.Ethereal);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SculptingStrike;

impl Hooks<CardUid> for SculptingStrike {}

impl CardBehavior for SculptingStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        // `GetKeywordsWithSources(KeywordSources.Local)`: the card's own keywords, without combat modifiers.
        let filter = |g: &Game, c: CardUid| !g.card(c).keywords.contains(Keywords::ETHEREAL);
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(1), Some(&filter), ModelRef::Card(me))?;
        if let Some(&c) = sel.first() {
            CardCmd::apply_keyword(cx.g, c, Keywords::ETHEREAL);
        }
        Ok(())
    }
}
