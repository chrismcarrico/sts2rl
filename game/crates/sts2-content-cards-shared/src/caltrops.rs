// PORT-STATUS: done
//! `Caltrops` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Caltrops.cs`
//
// Other overrides: VisualCardPool, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Caltrops : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<ThornsPower>());
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<SilentCardPool>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<ThornsPower>(3m));
//     public Caltrops()
//         : base(1, CardType.Power, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<ThornsPower>(choiceContext, Owner.Creature, DynamicVars["ThornsPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["ThornsPower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Caltrops;

impl Hooks<CardUid> for Caltrops {}

impl CardBehavior for Caltrops {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = cx.card(me).var(Var::ThornsPower);
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::ThornsPower, amount)?;
        Ok(())
    }
}
