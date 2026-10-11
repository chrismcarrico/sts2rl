// PORT-STATUS: stub
//! `Unleash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Unleash.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Unleash : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(6m),
//         new ExtraDamageVar(1m).FromOsty(),
//         new CalculatedDamageVar(ValueProp.Move).FromOsty().WithMultiplier((CardModel card, Creature? _) =>
//         {
//             Creature osty = card.Owner.Osty;
//             return (osty != null && osty.IsAlive) ? osty.CurrentHp : 0;
//         })
//     });
//     public Unleash()
//         : base(1, CardType.Attack, CardRarity.Basic, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.CalculationBase.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Unleash;

impl Hooks<CardUid> for Unleash {}

impl CardBehavior for Unleash {
    fn ported(&self) -> bool {
        false
    }
}
