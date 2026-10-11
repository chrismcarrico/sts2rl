// PORT-STATUS: stub
//! `SevenStars` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SevenStars.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SevenStars : CardModel
// {
//     public override int CanonicalStarCost => 7;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(7m, ValueProp.Move),
//         new RepeatVar(7)
//     });
//     public SevenStars()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(DynamicVars.Repeat.IntValue).FromCard(this)
//             .TargetingAllOpponents(CombatState)
//             .WithHitFx("vfx/vfx_starry_impact", null, "slash_attack.mp3")
//             .SpawningHitVfxOnEachCreature()
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SevenStars;

impl Hooks<CardUid> for SevenStars {}

impl CardBehavior for SevenStars {
    fn ported(&self) -> bool {
        false
    }
}
