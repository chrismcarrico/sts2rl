// PORT-STATUS: done
//! `Juggling` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Juggling.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Juggling : CardModel
// {
//     public Juggling()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<JugglingPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Juggling;

impl Hooks<CardUid> for Juggling {}

impl CardBehavior for Juggling {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::JugglingPower, cx.owner_creature(me), Dec::ONE, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
