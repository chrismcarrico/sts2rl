// PORT-STATUS: done
//! `PhotonCut` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PhotonCut.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PhotonCut : CardModel
// {
//     private const string _putBackKey = "PutBack";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new CardsVar(1),
//         new DynamicVar("PutBack", 1m)
//     });
//     public PhotonCut()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash", null, "dagger_throw.mp3")
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         await CardPileCmd.Add(await CardSelectCmd.FromHand(prefs: new CardSelectorPrefs(SelectionScreenPrompt, DynamicVars["PutBack"].IntValue), context: choiceContext, player: Owner, filter: null, source: this), PileType.Draw, CardPilePosition.Top);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct PhotonCut;

impl Hooks<CardUid> for PhotonCut {}

impl CardBehavior for PhotonCut {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        let sel = CardSelectCmd::from_hand(cx, cx.owner(me), Prefs::source(cx.card(me).var_int(Var::PutBack)), None, ModelRef::Card(me))?;
        CardPileCmd::add_many(cx, &sel, PileType::Draw, CardPilePosition::Top, None)?;
        Ok(())
    }
}
