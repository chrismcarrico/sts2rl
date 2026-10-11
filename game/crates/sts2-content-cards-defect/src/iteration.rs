// PORT-STATUS: stub
//! `Iteration` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Iteration.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Iteration : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<IterationPower>(2m));
//     public Iteration()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<IterationPower>(choiceContext, Owner.Creature, DynamicVars["IterationPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["IterationPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Iteration;

impl Hooks<CardUid> for Iteration {}

impl CardBehavior for Iteration {
    fn ported(&self) -> bool {
        false
    }
}
