// PORT-STATUS: done
//! `Mawler` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Mawler.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Mawler : MonsterModel
// {
//     private const int _clawRepeat = 2;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 76, 72);
//     public override int MaxInitialHp => MinInitialHp;
//     private int RipAndTearDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     private int ClawDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("RIP_AND_TEAR_MOVE", RipAndTearMove, new SingleAttackIntent(RipAndTearDamage));
//         MoveState moveState2 = new MoveState("ROAR_MOVE", RoarMove, new DebuffIntent());
//         MoveState moveState3 = new MoveState("CLAW_MOVE", ClawMove, new MultiAttackIntent(ClawDamage, 2));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat, 1f);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.UseOnlyOnce, 1f);
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CannotRepeat, 1f);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState3);
//     }
//     private async Task RipAndTearMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(RipAndTearDamage).FromMonster(this).WithAttackerAnim("Attack", 0.35f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task RoarMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, 3m, Creature, null);
//     }
//     private async Task ClawMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ClawDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.35f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("roar");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::{attack, multi_attack};

pub struct Mawler;

const RIP_AND_TEAR_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);
const CLAW_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);
/// `_clawRepeat`
const CLAW_REPEAT: i32 = 2;

impl Hooks<CreatureId> for Mawler {}

impl MonsterBehavior for Mawler {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let rip_and_tear = b.mv("RIP_AND_TEAR_MOVE", rip_and_tear_move, vec![Intent::SingleAttack(RIP_AND_TEAR_DAMAGE.into())]);
            let roar = b.mv("ROAR_MOVE", roar_move, vec![Intent::Debuff]);
            let claw = b.mv("CLAW_MOVE", claw_move, vec![Intent::MultiAttack(CLAW_DAMAGE.into(), CLAW_REPEAT.into())]);
            let rand = b.random("RAND");
            b.follow(rip_and_tear, rand);
            b.follow(roar, rand);
            b.follow(claw, rand);
            b.branch(rand, rip_and_tear, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, roar, MoveRepeatType::UseOnlyOnce, 1.0);
            b.branch(rand, claw, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(claw);
        })
    }
}

fn rip_and_tear_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(RIP_AND_TEAR_DAMAGE))
}

fn roar_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, Dec::from_i32(3), Some(me), None)?;
    Ok(())
}

fn claw_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(CLAW_DAMAGE), CLAW_REPEAT)
}
