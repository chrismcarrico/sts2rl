// PORT-STATUS: stub
//! `Bludgeon` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Bludgeon.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Bludgeon : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(32m, ValueProp.Move));
//     public Bludgeon()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithAttackerAnim(Ironclad.GetHeavyAnimIfApplicable(Owner.Character), Ironclad.GetHeavyAttackDelayIfApplicable(Owner.Character))
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(10m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bludgeon;

impl Hooks<CardUid> for Bludgeon {}

impl CardBehavior for Bludgeon {
    fn ported(&self) -> bool {
        false
    }
}
