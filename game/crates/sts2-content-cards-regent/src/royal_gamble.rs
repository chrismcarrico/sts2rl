// PORT-STATUS: done
//! `RoyalGamble` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RoyalGamble.cs`
//
// Other overrides: CanonicalStarCost, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RoyalGamble : CardModel
// {
//     public override int CanonicalStarCost => 5;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(9));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public RoyalGamble()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.AttackAnimDelay);
//         await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoyalGamble;

impl Hooks<CardUid> for RoyalGamble {}

impl CardBehavior for RoyalGamble {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PlayerCmd::gain_stars(cx, cx.owner(me), cx.card(me).var(Var::Stars))
    }
}
