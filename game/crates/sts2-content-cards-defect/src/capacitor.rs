// PORT-STATUS: done
//! `Capacitor` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Capacitor.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Capacitor : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(2));
//     public Capacitor()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await OrbCmd.AddSlots(Owner, DynamicVars.Repeat.IntValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Capacitor;

impl Hooks<CardUid> for Capacitor {}

impl CardBehavior for Capacitor {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = cx.card(me).var_int(Var::Repeat);
        OrbCmd::add_slots(cx, cx.owner(me), amount)?;
        Ok(())
    }
}
