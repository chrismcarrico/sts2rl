// PORT-STATUS: done
//! `DanseMacabre` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DanseMacabre.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DanseMacabre : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<DanseMacabrePower>(4m),
//         new EnergyVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public DanseMacabre()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<DanseMacabrePower>(choiceContext, Owner.Creature, DynamicVars["DanseMacabrePower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["DanseMacabrePower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DanseMacabre;

impl Hooks<CardUid> for DanseMacabre {}

impl CardBehavior for DanseMacabre {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::DanseMacabrePower, cx.owner_creature(me), cx.card(me).var(Var::DanseMacabrePower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
