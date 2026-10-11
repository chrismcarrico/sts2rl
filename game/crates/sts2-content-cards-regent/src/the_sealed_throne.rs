// PORT-STATUS: stub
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

pub struct TheSealedThrone;

impl Hooks<CardUid> for TheSealedThrone {}

impl CardBehavior for TheSealedThrone {
    fn ported(&self) -> bool {
        false
    }
}
