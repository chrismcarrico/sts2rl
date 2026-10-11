// PORT-STATUS: done
//! `Zapbot` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Zapbot.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Zapbot : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 24, 23);
//     private int ZapDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 14);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Creature);
//             FabricatorNormal.SetBotFallPosition(creatureNode);
//         }
//         await PowerCmd.Apply<HighVoltagePower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("ZAP", ZapMove, new SingleAttackIntent(ZapDamage));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ZapMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ZapDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::attack;

pub struct Zapbot;

const ZAP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 14);

impl Hooks<CreatureId> for Zapbot {}

impl MonsterBehavior for Zapbot {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let zap = b.mv("ZAP", zap_move, vec![Intent::SingleAttack(ZAP_DAMAGE.into())]);
            b.follow(zap, zap);
            b.initial(zap);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        // The `TestMode.IsOff` block only positions the creature node.
        PowerCmd::apply(cx, PowerId::HighVoltagePower, me, Dec::from_i32(2), Some(me), None)?;
        Ok(())
    }
}

fn zap_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(ZAP_DAMAGE))
}
