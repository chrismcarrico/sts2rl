// PORT-STATUS: done
//! `Afterimage` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Afterimage.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Afterimage : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<AfterimagePower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public Afterimage()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<AfterimagePower>(choiceContext, Owner.Creature, DynamicVars["AfterimagePower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Afterimage;

impl Hooks<CardUid> for Afterimage {}

impl CardBehavior for Afterimage {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::AfterimagePower, p, cx.card(me).var(Var::AfterimagePower), Some(p), Some(me))?;
        Ok(())
    }
}
