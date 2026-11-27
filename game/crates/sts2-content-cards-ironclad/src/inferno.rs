// PORT-STATUS: done
//! `Inferno` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Inferno.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Inferno : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<InfernoPower>(6m));
//     public Inferno()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         (await PowerCmd.Apply<InfernoPower>(choiceContext, Owner.Creature, DynamicVars["InfernoPower"].BaseValue, Owner.Creature, this))?.IncrementSelfDamage();
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["InfernoPower"].UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Inferno;

impl Hooks<CardUid> for Inferno {}

impl CardBehavior for Inferno {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let power = PowerCmd::apply(cx, PowerId::InfernoPower, cx.owner_creature(me), cx.card(me).var(Var::InfernoPower), Some(cx.owner_creature(me)), Some(me))?;
        if let Some(p) = power {
            // `InfernoPower.IncrementSelfDamage()`: `DynamicVars["SelfDamage"].BaseValue++`, kept in the power's data[0].
            cx.power_mut(p).data[0] += 1;
        }
        Ok(())
    }
}
