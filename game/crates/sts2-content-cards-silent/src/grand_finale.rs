// PORT-STATUS: stub
//! `GrandFinale` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/GrandFinale.cs`
//
// Other overrides: ShouldGlowGoldInternal, IsPlayable, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class GrandFinale : CardModel
// {
//     protected override bool ShouldGlowGoldInternal => IsPlayable;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(60m, ValueProp.Move));
//     protected override bool IsPlayable => PileType.Draw.GetPile(Owner).Cards.Count == 0;
//     public GrandFinale()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         NGrandFinaleVfx nGrandFinaleVfx = NGrandFinaleVfx.Create(Owner.Creature);
//         if (nGrandFinaleVfx != null)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(nGrandFinaleVfx);
//             await Cmd.Wait(NGrandFinaleVfx.totalAnticipationDuration);
//         }
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitVfxNode(NGrandFinaleImpactVfx.Create)
//             .WithHitFx(null, null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(15m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GrandFinale;

impl Hooks<CardUid> for GrandFinale {}

impl CardBehavior for GrandFinale {
    fn ported(&self) -> bool {
        false
    }
}
