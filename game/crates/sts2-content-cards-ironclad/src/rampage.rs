// PORT-STATUS: stub
//! `Rampage` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rampage.cs`
//
// Other overrides: OnPlay, AfterDowngraded, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rampage : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private decimal _extraDamageFromPlays;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(9m, ValueProp.Move),
//         new DynamicVar("Increase", 5m)
//     });
//     private decimal ExtraDamageFromPlays
//     {
//         get
//         {
//             return _extraDamageFromPlays;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamageFromPlays = value;
//         }
//     }
//     public Rampage()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         DynamicVars.Damage.BaseValue += DynamicVars["Increase"].BaseValue;
//         ExtraDamageFromPlays += DynamicVars["Increase"].BaseValue;
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue += ExtraDamageFromPlays;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Increase"].UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rampage;

impl Hooks<CardUid> for Rampage {}

impl CardBehavior for Rampage {
    fn ported(&self) -> bool {
        false
    }
}
