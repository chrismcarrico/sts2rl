// PORT-STATUS: done
//! `Buffer` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Buffer.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Buffer : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<BufferPower>(1m));
//     public Buffer()
//         : base(2, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<BufferPower>(choiceContext, Owner.Creature, DynamicVars["BufferPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["BufferPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Buffer;

impl Hooks<CardUid> for Buffer {}

impl CardBehavior for Buffer {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let owner = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::BufferPower, owner, cx.card(me).var(Var::BufferPower), Some(owner), Some(me))?;
        Ok(())
    }
}
