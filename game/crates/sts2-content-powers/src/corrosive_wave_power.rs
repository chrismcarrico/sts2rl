// PORT-STATUS: stub
//! `CorrosiveWavePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CorrosiveWavePower.cs`
//
// Hooks overridden in C#: AfterCardDrawn, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CorrosiveWavePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return;
//         }
//         Flash();
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(hittableEnemy);
//             if (nCreature != null)
//             {
//                 NGaseousImpactVfx child = NGaseousImpactVfx.Create(nCreature.VfxSpawnPosition, new Color("83eb85"));
//                 NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child);
//             }
//         }
//         await PowerCmd.Apply<PoisonPower>(choiceContext, CombatState.HittableEnemies, Amount, Owner, null);
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CorrosiveWavePower;

impl Hooks<PowerRef> for CorrosiveWavePower {}

impl PowerBehavior for CorrosiveWavePower {
    fn ported(&self) -> bool {
        false
    }
}
