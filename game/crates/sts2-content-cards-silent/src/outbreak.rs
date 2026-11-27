// PORT-STATUS: done
//! `Outbreak` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Outbreak.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Outbreak : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<OutbreakPower>(11m),
//         new RepeatVar(3)
//     });
//     public Outbreak()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<OutbreakPower>(choiceContext, Owner.Creature, DynamicVars["OutbreakPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["OutbreakPower"].UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Outbreak;

impl Hooks<CardUid> for Outbreak {}

impl CardBehavior for Outbreak {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::OutbreakPower, p, cx.card(me).var(Var::OutbreakPower), Some(p), Some(me))?;
        Ok(())
    }
}
