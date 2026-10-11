// PORT-STATUS: stub
//! `BulletTime` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BulletTime.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BulletTime : CardModel
// {
//     public BulletTime()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         foreach (CardModel card in PileType.Hand.GetPile(Owner).Cards)
//         {
//             if (!card.EnergyCost.CostsX)
//             {
//                 card.SetToFreeThisTurn();
//             }
//         }
//         await PowerCmd.Apply<NoDrawPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BulletTime;

impl Hooks<CardUid> for BulletTime {}

impl CardBehavior for BulletTime {
    fn ported(&self) -> bool {
        false
    }
}
