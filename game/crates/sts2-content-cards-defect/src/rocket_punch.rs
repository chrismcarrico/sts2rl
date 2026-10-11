// PORT-STATUS: stub
//! `RocketPunch` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RocketPunch.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RocketPunch : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(13m, ValueProp.Move),
//         new CardsVar(1)
//     });
//     public RocketPunch()
//         : base(2, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     public override Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Type != CardType.Status)
//         {
//             return Task.CompletedTask;
//         }
//         EnergyCost.SetUntilPlayed(0);
//         return Task.CompletedTask;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RocketPunch;

impl Hooks<CardUid> for RocketPunch {}

impl CardBehavior for RocketPunch {
    fn ported(&self) -> bool {
        false
    }
}
