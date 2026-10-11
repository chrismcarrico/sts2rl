// PORT-STATUS: stub
//! `FranticEscape` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FranticEscape.cs`
//
// Other overrides: MaxUpgradeLevel, CanBeGeneratedInCombat, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FranticEscape : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             SandpitPower sandpitPower = GetSandpitEnemy()?.GetPower<SandpitPower>();
//             if (sandpitPower == null)
//             {
//                 return new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<SandpitPower>());
//             }
//             return sandpitPower.HoverTips;
//         }
//     }
//     public override int MaxUpgradeLevel => 0;
//     public override bool CanBeGeneratedInCombat => false;
//     public FranticEscape()
//         : base(1, CardType.Status, CardRarity.Status, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         Creature sandpitEnemy = GetSandpitEnemy();
//         SandpitPower sandpitPower = sandpitEnemy?.Powers.OfType<SandpitPower>().FirstOrDefault((SandpitPower s) => s.Target == Owner.Creature);
//         if (sandpitPower != null)
//         {
//             await PowerCmd.ModifyAmount(choiceContext, sandpitPower, 1m, sandpitEnemy, this);
//         }
//         EnergyCost.AddThisCombat(1);
//     }
//     private Creature? GetSandpitEnemy()
//     {
//         return CombatState?.Enemies.FirstOrDefault((Creature c) => c.HasPower<SandpitPower>());
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FranticEscape;

impl Hooks<CardUid> for FranticEscape {}

impl CardBehavior for FranticEscape {
    fn ported(&self) -> bool {
        false
    }
}
