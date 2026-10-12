// PORT-STATUS: done
//! `HunterKiller` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/HunterKiller.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfx, DeathSfx, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class HunterKiller : MonsterModel
// {
//     private const string _tripleAttackTrigger = "TripleAttack";
//     private const int _punctureRepeat = 3;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 126, 121);
//     public override int MaxInitialHp => MinInitialHp;
//     private int BiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 17);
//     private int PunctureDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     public override string TakeDamageSfx => "event:/sfx/enemy/enemy_attacks/hunter_killer/hunter_killer_hurt";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/hunter_killer/hunter_killer_die";
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TENDERIZING_GOOP_MOVE", GoopMove, new DebuffIntent());
//         MoveState moveState2 = new MoveState("BITE_MOVE", BiteMove, new SingleAttackIntent(BiteDamage));
//         MoveState moveState3 = new MoveState("PUNCTURE_MOVE", PunctureMove, new MultiAttackIntent(PunctureDamage, 3));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState3, 2);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task GoopMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.4f);
//         await PowerCmd.Apply<TenderPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task BiteMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BiteDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task PunctureMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PunctureDamage).WithHitCount(3).OnlyPlayAnimOnce()
//             .FromMonster(this)
//             .WithAttackerAnim("TripleAttack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_triple");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState5.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("TripleAttack", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct HunterKiller;

const PUNCTURE_REPEAT: i32 = 3;
const BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 17);
const PUNCTURE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);

impl Hooks<CreatureId> for HunterKiller {}

impl MonsterBehavior for HunterKiller {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let goop = b.mv("TENDERIZING_GOOP_MOVE", goop_move, vec![Intent::Debuff]);
            let bite = b.mv("BITE_MOVE", bite_move, vec![Intent::SingleAttack(BITE_DAMAGE.into())]);
            let puncture = b.mv("PUNCTURE_MOVE", puncture_move, vec![Intent::MultiAttack(PUNCTURE_DAMAGE.into(), PUNCTURE_REPEAT.into())]);
            let rand = b.random("RAND");
            b.follow(goop, rand);
            b.follow(bite, rand);
            b.follow(puncture, rand);
            b.branch(rand, bite, MoveRepeatType::CannotRepeat, 1.0);
            b.branch_times(rand, puncture, 2, 1.0);
            b.initial(goop);
        })
    }
}

fn goop_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::TenderPower, targets, Dec::ONE, Some(me), None)?;
    Ok(())
}

fn bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(BITE_DAMAGE), 1)
}

fn puncture_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PUNCTURE_DAMAGE), PUNCTURE_REPEAT)
}
