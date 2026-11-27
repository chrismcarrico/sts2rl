// PORT-STATUS: done
//! `Loop` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Loop.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Loop : CardModel
// {
//     private const string _loopKey = "Loop";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Loop", 1m));
//     public Loop()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<LoopPower>(choiceContext, Owner.Creature, DynamicVars["Loop"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Loop"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Loop;

impl Hooks<CardUid> for Loop {}

impl CardBehavior for Loop {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::LoopPower, owner, cx.card(me).var(Var::Loop), Some(owner), Some(me))?;
        Ok(())
    }
}
