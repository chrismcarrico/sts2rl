// PORT-STATUS: done
//! `Spinner` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Spinner.cs`
//
// Other overrides: OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Spinner : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SpinnerPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<GlassOrb>()
//     });
//     public Spinner()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         if (IsUpgraded)
//         {
//             await OrbCmd.Channel<GlassOrb>(new ThrowingPlayerChoiceContext(), Owner);
//         }
//         await PowerCmd.Apply<SpinnerPower>(choiceContext, Owner.Creature, DynamicVars["SpinnerPower"].BaseValue, Owner.Creature, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Spinner;

impl Hooks<CardUid> for Spinner {}

impl CardBehavior for Spinner {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        if cx.card(me).is_upgraded() {
            OrbCmd::channel(cx, cx.owner(me), OrbId::GlassOrb)?;
        }
        PowerCmd::apply(cx, PowerId::SpinnerPower, owner, cx.card(me).var(Var::SpinnerPower), Some(owner), Some(me))?;
        Ok(())
    }
}
