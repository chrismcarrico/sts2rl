// PORT-STATUS: stub
//! `Maul` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Maul.cs`
//
// Other overrides: OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Maul : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private decimal _extraDamageFromMaulPlays;
//     private decimal ExtraDamageFromMaulPlays
//     {
//         get
//         {
//             return _extraDamageFromMaulPlays;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamageFromMaulPlays = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new DynamicVar("Increase", 1m)
//     });
//     public Maul()
//         : base(1, CardType.Attack, CardRarity.Ancient, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(2).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitVfxNode((Creature t) => NScratchVfx.Create(t, goingRight: true))
//             .Execute(choiceContext);
//         IEnumerable<Maul> enumerable = Owner.PlayerCombatState.AllCards.OfType<Maul>();
//         decimal baseValue = DynamicVars["Increase"].BaseValue;
//         foreach (Maul item in enumerable)
//         {
//             item.BuffFromMaulPlay(baseValue);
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
//         DynamicVars.Damage.BaseValue += ExtraDamageFromMaulPlays;
//     }
//     private void BuffFromMaulPlay(decimal extraDamage)
//     {
//         DynamicVars.Damage.BaseValue += extraDamage;
//         ExtraDamageFromMaulPlays += extraDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Maul;

impl Hooks<CardUid> for Maul {}

impl CardBehavior for Maul {
    fn ported(&self) -> bool {
        false
    }
}
