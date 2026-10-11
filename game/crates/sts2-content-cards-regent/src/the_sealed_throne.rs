// PORT-STATUS: done
//! `TheSealedThrone` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TheSealedThrone.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TheSealedThrone : CardModel
// {
//     public override int CanonicalStarCost => 3;
//     public TheSealedThrone()
//         : base(1, CardType.Power, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<TheSealedThronePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::apply_self;

pub struct TheSealedThrone;

impl Hooks<CardUid> for TheSealedThrone {}

impl CardBehavior for TheSealedThrone {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::TheSealedThronePower, Dec::ONE)?;
        Ok(())
    }
}
