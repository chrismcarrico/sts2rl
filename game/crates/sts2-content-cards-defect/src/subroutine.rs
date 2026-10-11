// PORT-STATUS: stub
//! `Subroutine` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Subroutine.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Subroutine : CardModel
// {
//     public Subroutine()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<SubroutinePower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Subroutine;

impl Hooks<CardUid> for Subroutine {}

impl CardBehavior for Subroutine {
    fn ported(&self) -> bool {
        false
    }
}
