// PORT-STATUS: done
//! `Rocket` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Rocket.cs`
//
// Hooks overridden in C#: AfterCurrentHpChanged, BeforeDeath
// Other overrides: DeathSfx, ShouldFadeAfterDeath, ShouldDisappearFromDoom, DeathAnimLengthOverride, MinInitialHp, MaxInitialHp, GenerateMoveStateMachine, AfterAddedToRoom, BeforeRemovedFromRoom
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Rocket : MonsterModel
// {
//     private const string _attackSlamSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_attack_slam";
//     private const string _attackSnapSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_attack_snap";
//     private const string _attackRegrowSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_regrow";
//     private const string _buffSfxLoop = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_buff";
//     private const string _rocketSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_rocket";
//     private NKaiserCrabBossBackground? _background;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_die";
//     public override bool ShouldFadeAfterDeath => false;
//     public override bool ShouldDisappearFromDoom => false;
//     public override float DeathAnimLengthOverride => 2.5f;
//     private NKaiserCrabBossBackground Background
//     {
//         get
//         {
//             AssertMutable();
//             if (_background == null)
//             {
//                 Control control = NCombatRoom.Instance?.Background ?? NBestiary.Instance?.Layout ?? throw new InvalidOperationException();
//                 _background = control.GetNode<NKaiserCrabBossBackground>("%KaiserCrab");
//             }
//             return _background;
//         }
//     }
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 209, 199);
//     public override int MaxInitialHp => MinInitialHp;
//     private int TargetingReticleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int PrecisionBeamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 20, 18);
//     private int LaserDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 35, 31);
//     private int ChargeUpStrengthGain => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TARGETING_RETICLE_MOVE", TargetingReticleMove, new SingleAttackIntent(TargetingReticleDamage));
//         MoveState moveState2 = new MoveState("PRECISION_BEAM_MOVE", PrecisionBeamMove, new SingleAttackIntent(PrecisionBeamDamage));
//         MoveState moveState3 = new MoveState("CHARGE_UP_MOVE", ChargeUpMove, new BuffIntent());
//         MoveState moveState4 = new MoveState("LASER_MOVE", LaserMove, new SingleAttackIntent(LaserDamage));
//         MoveState moveState5 = new MoveState("RECHARGE_MOVE", RechargeMove, new SleepIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SurroundedPower>(new ThrowingPlayerChoiceContext(), CombatState.GetOpponentsOf(Creature), 1m, Creature, null);
//         await PowerCmd.Apply<BackAttackRightPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         await PowerCmd.Apply<CrabRagePower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         Background.SetVisible(visible: true);
//     }
//     public override Task AfterCurrentHpChanged(Creature creature, decimal delta)
//     {
//         if (creature != Creature || delta >= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         Background.PlayHurtAnim(NKaiserCrabBossBackground.ArmSide.Right);
//         return Task.CompletedTask;
//     }
//     public override Task BeforeDeath(Creature creature)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         NAudioManager.Instance.PlayOneShot(DeathSfx);
//         Background.PlayArmDeathAnim(NKaiserCrabBossBackground.ArmSide.Right);
//         if (CombatManager.Instance.IsOverOrEnding)
//         {
//             Background.PlayBodyDeathAnim();
//             NRunMusicController.Instance?.UpdateMusicParameter("kaiser_crab_progress", 5f);
//         }
//         else
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("kaiser_crab_progress", 1f);
//         }
//         return Task.CompletedTask;
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_buff");
//     }
//     private async Task TargetingReticleMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_attack_snap");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Right, "attack", 0.35f);
//         await DamageCmd.Attack(TargetingReticleDamage).FromMonster(this).WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task PrecisionBeamMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_attack_slam");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Right, "attack_med", 0.5f);
//         await DamageCmd.Attack(PrecisionBeamDamage).FromMonster(this).WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(null);
//     }
//     private async Task ChargeUpMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.PlayLoop(Creature, "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_buff");
//         await Background.PlayRightSideChargeUpAnim(0.7f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, ChargeUpStrengthGain, Creature, null);
//     }
//     private async Task LaserMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_buff");
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_rocket");
//         await Background.PlayRightSideHeavy(0.5f);
//         await DamageCmd.Attack(LaserDamage).FromMonster(this).WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task RechargeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_right_regrow");
//         await Background.PlayRightRecharge(0.5f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct Rocket;

const TARGETING_RETICLE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const PRECISION_BEAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 20, 18);
const LASER_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 35, 31);
const CHARGE_UP_STRENGTH_GAIN: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);

// DROPPED(AfterCurrentHpChanged): background hurt animation.
// DROPPED(BeforeDeath): death SFX, background animations and music parameter.
impl Hooks<CreatureId> for Rocket {}

impl MonsterBehavior for Rocket {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let reticle = b.mv("TARGETING_RETICLE_MOVE", targeting_reticle_move, vec![Intent::SingleAttack(TARGETING_RETICLE_DAMAGE.into())]);
            let beam = b.mv("PRECISION_BEAM_MOVE", precision_beam_move, vec![Intent::SingleAttack(PRECISION_BEAM_DAMAGE.into())]);
            let charge = b.mv("CHARGE_UP_MOVE", charge_up_move, vec![Intent::Buff]);
            let laser = b.mv("LASER_MOVE", laser_move, vec![Intent::SingleAttack(LASER_DAMAGE.into())]);
            let recharge = b.mv("RECHARGE_MOVE", recharge_move, vec![Intent::Sleep]);
            b.follow(reticle, beam);
            b.follow(beam, charge);
            b.follow(charge, laser);
            b.follow(laser, recharge);
            b.follow(recharge, reticle);
            b.initial(reticle);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        let opponents = cx.opponents_of(me);
        PowerCmd::apply_all(cx, PowerId::SurroundedPower, &opponents, Dec::ONE, Some(me), None)?;
        PowerCmd::apply(cx, PowerId::BackAttackRightPower, me, Dec::ONE, Some(me), None)?;
        PowerCmd::apply(cx, PowerId::CrabRagePower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }

    // DROPPED: BeforeRemovedFromRoom: stops an SFX loop.

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}

fn targeting_reticle_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(TARGETING_RETICLE_DAMAGE), 1)
}

fn precision_beam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PRECISION_BEAM_DAMAGE), 1)
}

fn charge_up_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(CHARGE_UP_STRENGTH_GAIN)), Some(me), None)?;
    Ok(())
}

fn laser_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(LASER_DAMAGE), 1)
}

fn recharge_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}
