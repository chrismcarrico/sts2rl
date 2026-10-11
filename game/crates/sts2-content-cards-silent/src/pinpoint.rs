// PORT-STATUS: stub
//! `Pinpoint` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Pinpoint.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterCardPlayed
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Pinpoint : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(15m, ValueProp.Move));
//     public Pinpoint()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         if (IsClone)
//         {
//             return Task.CompletedTask;
//         }
//         int amount = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.CardPlay.Card.Type == CardType.Skill && e.CardPlay.Card.Owner == Owner && e.HappenedThisTurn(CombatState));
//         ReduceCostBy(amount);
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Type != CardType.Skill)
//         {
//             return Task.CompletedTask;
//         }
//         ReduceCostBy(1);
//         return Task.CompletedTask;
//     }
//     private void ReduceCostBy(int amount)
//     {
//         EnergyCost.AddThisTurn(-amount);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Pinpoint;

impl Hooks<CardUid> for Pinpoint {}

impl CardBehavior for Pinpoint {
    fn ported(&self) -> bool {
        false
    }
}
