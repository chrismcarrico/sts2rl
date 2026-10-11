// PORT-STATUS: done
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

hooks! { impl Hooks<PowerRef> for NoxiousFumesPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        let enemies = cx.hittable_enemies();
        let amount = Dec::from_i32(cx.power(me).amount);
        PowerCmd::apply_all(cx, PowerId::PoisonPower, &enemies, amount, Some(me.owner), None)?;
        Ok(())
    }

}}

impl PowerBehavior for NoxiousFumesPower {}
