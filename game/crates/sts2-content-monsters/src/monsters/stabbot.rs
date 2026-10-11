// PORT-STATUS: done
//! `Stabbot` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Stabbot.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Stabbot : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 24, 23);
//     private int StabDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 12, 11);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override Task AfterAddedToRoom()
//     {
//         base.AfterAddedToRoom();
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Creature);
//             FabricatorNormal.SetBotFallPosition(creatureNode);
//         }
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("STAB_MOVE", StabMove, new SingleAttackIntent(StabDamage), new DebuffIntent());
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task StabMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StabDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::attack;

pub struct Stabbot;

const STAB_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 12, 11);

impl Hooks<CreatureId> for Stabbot {}

impl MonsterBehavior for Stabbot {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let stab = b.mv("STAB_MOVE", stab_move, vec![Intent::SingleAttack(STAB_DAMAGE.into()), Intent::Debuff]);
            b.follow(stab, stab);
            b.initial(stab);
        })
    }
    // DROPPED: AfterAddedToRoom: only positions the creature node (FabricatorNormal.SetBotFallPosition).
}

fn stab_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(STAB_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::ONE, Some(me), None)?;
    Ok(())
}
