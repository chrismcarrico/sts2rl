// PORT-STATUS: done
//! `BiasedCognition` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BiasedCognition.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BiasedCognition : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FocusPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<FocusPower>(4m),
//         new PowerVar<BiasedCognitionPower>(1m)
//     });
//     public BiasedCognition()
//         : base(1, CardType.Power, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<FocusPower>(choiceContext, Owner.Creature, DynamicVars["FocusPower"].BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<BiasedCognitionPower>(choiceContext, Owner.Creature, DynamicVars["BiasedCognitionPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["FocusPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BiasedCognition;

impl Hooks<CardUid> for BiasedCognition {}

impl CardBehavior for BiasedCognition {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::FocusPower, owner, cx.card(me).var(Var::FocusPower), Some(owner), Some(me))?;
        PowerCmd::apply(cx, PowerId::BiasedCognitionPower, owner, cx.card(me).var(Var::BiasedCognitionPower), Some(owner), Some(me))?;
        Ok(())
    }
}
