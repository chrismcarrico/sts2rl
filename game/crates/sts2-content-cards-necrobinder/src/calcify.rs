// PORT-STATUS: done
//! `Calcify` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Calcify.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Calcify : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<CalcifyPower>(4m));
//     public Calcify()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<CalcifyPower>(choiceContext, Owner.Creature, DynamicVars["CalcifyPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["CalcifyPower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Calcify;

impl Hooks<CardUid> for Calcify {}

impl CardBehavior for Calcify {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::CalcifyPower, cx.owner_creature(me), cx.card(me).var(Var::CalcifyPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
