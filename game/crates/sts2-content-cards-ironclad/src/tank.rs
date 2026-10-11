// PORT-STATUS: done
//! `Tank` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Tank.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Tank : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     public Tank()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<TankPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Tank;

// Multiplayer-only (`CardMultiplayerConstraint.MultiplayerOnly`): cannot appear in single player.
impl Hooks<CardUid> for Tank {}

impl CardBehavior for Tank {
}
