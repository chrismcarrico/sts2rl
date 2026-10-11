// PORT-STATUS: stub
//! `NoxiousFumesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NoxiousFumesPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NoxiousFumesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         Flash();
//         await Cmd.CustomScaledWait(0.2f, 0.4f);
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(hittableEnemy);
//             if (nCreature != null)
//             {
//                 NGaseousImpactVfx child = NGaseousImpactVfx.Create(nCreature.VfxSpawnPosition, new Color("83eb85"));
//                 NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child);
//             }
//         }
//         await PowerCmd.Apply<PoisonPower>(new ThrowingPlayerChoiceContext(), CombatState.HittableEnemies, Amount, Owner, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoxiousFumesPower;

impl Hooks<PowerRef> for NoxiousFumesPower {}

impl PowerBehavior for NoxiousFumesPower {
    fn ported(&self) -> bool {
        false
    }
}
