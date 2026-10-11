// PORT-STATUS: done
//! `Tyranny` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Tyranny.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Tyranny : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public Tyranny()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<TyrannyPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::apply_self;

pub struct Tyranny;

impl Hooks<CardUid> for Tyranny {}

impl CardBehavior for Tyranny {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::TyrannyPower, Dec::ONE)?;
        Ok(())
    }
}
