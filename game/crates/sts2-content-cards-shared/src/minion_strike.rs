// PORT-STATUS: done
//! `MinionStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MinionStrike.cs`
//
// Other overrides: CanonicalTags, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MinionStrike : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag>
//     {
//         CardTag.Strike,
//         CardTag.Minion
//     };
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(6m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     public MinionStrike()
//         : base(0, CardType.Attack, CardRarity.Token, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MinionStrike;

impl Hooks<CardUid> for MinionStrike {}

impl CardBehavior for MinionStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
