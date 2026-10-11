// PORT-STATUS: stub
//! `CelestialMight` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CelestialMight.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CelestialMight : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(6m, ValueProp.Move),
//         new RepeatVar(3)
//     });
//     public CelestialMight()
//         : base(2, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_starry_impact", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Repeat.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CelestialMight;

impl Hooks<CardUid> for CelestialMight {}

impl CardBehavior for CelestialMight {
    fn ported(&self) -> bool {
        false
    }
}
