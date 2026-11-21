// PORT-STATUS: done
//! `Feral` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Feral.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Feral : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<FeralPower>(1m));
//     public Feral()
//         : base(2, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<FeralPower>(choiceContext, Owner.Creature, DynamicVars["FeralPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Feral;

impl Hooks<CardUid> for Feral {}

impl CardBehavior for Feral {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::FeralPower, owner, cx.card(me).var(Var::FeralPower), Some(owner), Some(me))?;
        Ok(())
    }
}
