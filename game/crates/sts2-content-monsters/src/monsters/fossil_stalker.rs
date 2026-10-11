// PORT-STATUS: done
//! `FossilStalker` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/FossilStalker.cs`
//
// Other overrides: HasPhobiaSpineSkin, MinInitialHp, MaxInitialHp, TakeDamageSfxType, HurtSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class FossilStalker : MonsterModel
// {
//     private const string _attackDoubleTrigger = "AttackDouble";
//     private const string _attackBuff = "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_attack_buff";
//     private const string _attackDouble = "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_attack_double";
//     private const string _attackSingle = "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_attack_single";
//     protected override bool HasPhobiaSpineSkin => true;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 54, 51);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 56, 53);
//     private int TackleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 9);
//     private int LatchDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 12);
//     private int LashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int LashRepeat => 2;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_hurt";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SuckPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TACKLE_MOVE", TackleMove, new SingleAttackIntent(TackleDamage), new DebuffIntent());
//         MoveState moveState2 = new MoveState("LATCH_MOVE", LatchMove, new SingleAttackIntent(LatchDamage));
//         MoveState moveState3 = new MoveState("LASH_MOVE", LashAttack, new MultiAttackIntent(LashDamage, LashRepeat));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState3.FollowUpState = (moveState.FollowUpState = (moveState2.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState2, 2);
//         randomBranchState.AddBranch(moveState, 2);
//         randomBranchState.AddBranch(moveState3, 2);
//         list.Add(randomBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task TackleMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(TackleDamage).FromMonster(this).WithAttackerAnim("Cast", 0.35f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_attack_buff")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task LatchMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(LatchDamage).FromMonster(this).WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_attack_single")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task LashAttack(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(LashDamage).WithHitCount(LashRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackDouble", 0.2f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/fossil_stalker/fossil_stalker_attack_double")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState5 = new AnimState("attack_double");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         creatureAnimator.AddAnyState("AttackDouble", animState5);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FossilStalker;

const TACKLE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 9);
const LATCH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 12);
const LASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const LASH_REPEAT: i32 = 2;

impl Hooks<CreatureId> for FossilStalker {}

impl MonsterBehavior for FossilStalker {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let tackle = b.mv("TACKLE_MOVE", tackle_move, vec![Intent::SingleAttack(TACKLE_DAMAGE.into()), Intent::Debuff]);
            let latch = b.mv("LATCH_MOVE", latch_move, vec![Intent::SingleAttack(LATCH_DAMAGE.into())]);
            let lash = b.mv("LASH_MOVE", lash_attack, vec![Intent::MultiAttack(LASH_DAMAGE.into(), LASH_REPEAT.into())]);
            let rand = b.random("RAND");
            b.follow(lash, rand);
            b.follow(tackle, rand);
            b.follow(latch, rand);
            b.branch_times(rand, latch, 2, 1.0);
            b.branch_times(rand, tackle, 2, 1.0);
            b.branch_times(rand, lash, 2, 1.0);
            b.initial(latch);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::SuckPower, me, dec!(3), Some(me), None)?;
        Ok(())
    }
}

fn tackle_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(TACKLE_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, dec!(1), Some(me), None)?;
    Ok(())
}

fn latch_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(LATCH_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn lash_attack(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(LASH_DAMAGE))).with_hit_count(LASH_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}
