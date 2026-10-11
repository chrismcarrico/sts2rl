// PORT-STATUS: stub
//! `Claw` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Claw.cs`
//
// Other overrides: OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Claw : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private decimal _extraDamageFromClawPlays;
//     private decimal ExtraDamageFromClawPlays
//     {
//         get
//         {
//             return _extraDamageFromClawPlays;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamageFromClawPlays = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(3m, ValueProp.Move),
//         new DynamicVar("Increase", 2m)
//     });
//     public Claw()
//         : base(0, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitVfxNode((Creature t) => NScratchVfx.Create(t, goingRight: true))
//             .Execute(choiceContext);
//         IEnumerable<Claw> enumerable = Owner.PlayerCombatState.AllCards.OfType<Claw>();
//         decimal baseValue = DynamicVars["Increase"].BaseValue;
//         foreach (Claw item in enumerable)
//         {
//             item.BuffFromClawPlay(baseValue);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(1m);
//         DynamicVars["Increase"].UpgradeValueBy(1m);
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue += ExtraDamageFromClawPlays;
//     }
//     private void BuffFromClawPlay(decimal extraDamage)
//     {
//         DynamicVars.Damage.BaseValue += extraDamage;
//         ExtraDamageFromClawPlays += extraDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Claw;

impl Hooks<CardUid> for Claw {}

impl CardBehavior for Claw {
    fn ported(&self) -> bool {
        false
    }
}
