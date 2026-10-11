// PORT-STATUS: stub
//! `KinglyKick` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/KinglyKick.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class KinglyKick : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(27m, ValueProp.Move));
//     public KinglyKick()
//         : base(4, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash", null, "heavy_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(8m);
//     }
//     public override Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         EnergyCost.AddThisCombat(-1);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KinglyKick;

impl Hooks<CardUid> for KinglyKick {}

impl CardBehavior for KinglyKick {
    fn ported(&self) -> bool {
        false
    }
}
