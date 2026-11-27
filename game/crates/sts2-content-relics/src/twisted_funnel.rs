// PORT-STATUS: done
//! `TwistedFunnel` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TwistedFunnel.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TwistedFunnel : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(4m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature) || Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return;
//         }
//         Flash();
//         foreach (Creature hittableEnemy in Owner.Creature.CombatState.HittableEnemies)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NSmokePuffVfx.Create(hittableEnemy, NSmokePuffVfx.SmokePuffColor.Green));
//         }
//         await Cmd.CustomScaledWait(0.2f, 0.4f);
//         foreach (Creature hittableEnemy2 in Owner.Creature.CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<PoisonPower>(choiceContext, hittableEnemy2, DynamicVars["PoisonPower"].IntValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TwistedFunnel;

hooks! { impl Hooks<RelicRef> for TwistedFunnel {
    fn before_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let p = cx.owner_creature(_me);
        if !participants.contains(&p) || cx.combat().turn_number > 1 {
            return Ok(());
        }
        for enemy in cx.hittable_enemies() {
            let amount = Dec::from_i32(cx.relic_var(RelicId::TwistedFunnel, Var::PoisonPower).trunc_i32());
            PowerCmd::apply(cx, PowerId::PoisonPower, enemy, amount, Some(p), None)?;
        }
        Ok(())
    }

}}

impl RelicBehavior for TwistedFunnel {}
