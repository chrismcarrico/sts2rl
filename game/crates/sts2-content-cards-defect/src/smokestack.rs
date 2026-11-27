// PORT-STATUS: done
//! `Smokestack` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Smokestack.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Smokestack : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SmokestackPower>(5m));
//     public Smokestack()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SmokestackPower>(choiceContext, Owner.Creature, DynamicVars["SmokestackPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["SmokestackPower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Smokestack;

impl Hooks<CardUid> for Smokestack {}

impl CardBehavior for Smokestack {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::SmokestackPower, owner, cx.card(me).var(Var::SmokestackPower), Some(owner), Some(me))?;
        Ok(())
    }
}
