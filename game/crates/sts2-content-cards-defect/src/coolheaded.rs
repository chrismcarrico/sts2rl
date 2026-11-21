// PORT-STATUS: done
//! `Coolheaded` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Coolheaded.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Coolheaded : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<FrostOrb>()
//     });
//     public Coolheaded()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await OrbCmd.Channel<FrostOrb>(choiceContext, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Coolheaded;

impl Hooks<CardUid> for Coolheaded {}

impl CardBehavior for Coolheaded {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        OrbCmd::channel(cx, cx.owner(me), OrbId::FrostOrb)?;
        CardPileCmd::draw(cx, cx.owner(me), cx.card(me).var(Var::Cards), false)?;
        Ok(())
    }
}
