// PORT-STATUS: done
//! `SleightOfFlesh` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SleightOfFlesh.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SleightOfFlesh : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SleightOfFleshPower>(9m));
//     public SleightOfFlesh()
//         : base(2, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SleightOfFleshPower>(choiceContext, Owner.Creature, DynamicVars["SleightOfFleshPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["SleightOfFleshPower"].UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SleightOfFlesh;

impl Hooks<CardUid> for SleightOfFlesh {}

impl CardBehavior for SleightOfFlesh {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::SleightOfFleshPower, cx.owner_creature(me), cx.card(me).var(Var::SleightOfFleshPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
