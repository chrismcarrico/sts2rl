// PORT-STATUS: done
//! `HelloWorld` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HelloWorld.cs`
//
// Other overrides: VisualCardPool, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HelloWorld : CardModel
// {
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<DefectCardPool>();
//     public HelloWorld()
//         : base(1, CardType.Power, CardRarity.Event, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<HelloWorldPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HelloWorld;

impl Hooks<CardUid> for HelloWorld {}

impl CardBehavior for HelloWorld {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::HelloWorldPower, Dec::ONE)?;
        Ok(())
    }
}
