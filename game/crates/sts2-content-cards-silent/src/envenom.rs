// PORT-STATUS: done
//! `Envenom` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Envenom.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Envenom : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<EnvenomPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public Envenom()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<EnvenomPower>(choiceContext, Owner.Creature, DynamicVars["EnvenomPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["EnvenomPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Envenom;

impl Hooks<CardUid> for Envenom {}

impl CardBehavior for Envenom {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::EnvenomPower, p, cx.card(me).var(Var::EnvenomPower), Some(p), Some(me))?;
        Ok(())
    }
}
