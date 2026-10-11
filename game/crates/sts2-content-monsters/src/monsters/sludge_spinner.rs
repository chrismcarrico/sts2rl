// PORT-STATUS: done
//! `SludgeSpinner` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SludgeSpinner.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SludgeSpinner : MonsterModel
// {
//     private const string _rageMove = "RAGE_MOVE";
//     private const string _dashAttackSfx = "event:/sfx/enemy/enemy_attacks/sludge_spinner/sludge_spinner_attack_dash";
//     private const string _spinAttackSfx = "event:/sfx/enemy/enemy_attacks/sludge_spinner/sludge_spinner_attack_spin";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 41, 37);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 42, 39);
//     private int OilSprayDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int SlamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 12, 11);
//     private int RageDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("OIL_SPRAY_MOVE", OilSprayMove, new SingleAttackIntent(OilSprayDamage), new DebuffIntent());
//         MoveState moveState2 = new MoveState("SLAM_MOVE", SlamMove, new SingleAttackIntent(SlamDamage));
//         MoveState moveState3 = new MoveState("RAGE_MOVE", RageMove, new SingleAttackIntent(RageDamage), new BuffIntent());
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CannotRepeat);
//         list.Add(randomBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task OilSprayMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(OilSprayDamage).FromMonster(this).WithAttackerAnim("Cast", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/sludge_spinner/sludge_spinner_attack_spin")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task SlamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SlamDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/sludge_spinner/sludge_spinner_attack_dash")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task RageMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(RageDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/sludge_spinner/sludge_spinner_attack_dash")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("slam");
//         AnimState animState3 = new AnimState("spray");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "RAGE_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SludgeSpinner;

const OIL_SPRAY_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const SLAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 12, 11);
const RAGE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);

impl Hooks<CreatureId> for SludgeSpinner {}

impl MonsterBehavior for SludgeSpinner {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let oil_spray = b.mv("OIL_SPRAY_MOVE", oil_spray_move, vec![Intent::SingleAttack(OIL_SPRAY_DAMAGE.into()), Intent::Debuff]);
            let slam = b.mv("SLAM_MOVE", slam_move, vec![Intent::SingleAttack(SLAM_DAMAGE.into())]);
            let rage = b.mv("RAGE_MOVE", rage_move, vec![Intent::SingleAttack(RAGE_DAMAGE.into()), Intent::Buff]);
            let rand = b.random("RAND");
            b.follow(rage, rand);
            b.follow(slam, rand);
            b.follow(oil_spray, rand);
            b.branch(rand, oil_spray, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, slam, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, rage, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(oil_spray);
        })
    }
}

fn oil_spray_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(OIL_SPRAY_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, dec!(1), Some(me), None)?;
    Ok(())
}

fn slam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SLAM_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn rage_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(RAGE_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, dec!(3), Some(me), None)?;
    Ok(())
}
