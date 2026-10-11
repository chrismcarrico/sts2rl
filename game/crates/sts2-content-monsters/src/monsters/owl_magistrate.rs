// PORT-STATUS: done
//! `OwlMagistrate` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/OwlMagistrate.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, HurtSfx, DeathSfx, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class OwlMagistrate : MonsterModel
// {
//     private const int _peckAssaultRepeat = 6;
//     private const string _attackPeckAnimId = "attack_peck";
//     private const string _takeOffTrigger = "TakeOff";
//     private const string _attackPeckSfx = "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_attack_peck";
//     private const string _attackDiveSfx = "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_attack_dive";
//     private const string _takeOffSfx = "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_take_off";
//     private const string _flyLoopSfx = "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_fly_loop";
//     private bool _isFlying;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 247, 231);
//     public override int MaxInitialHp => MinInitialHp;
//     private int VerdictDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 36, 33);
//     private int ScrutinyDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 16);
//     private int PeckAssaultDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 4);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override string HurtSfx
//     {
//         get
//         {
//             if (!IsFlying)
//             {
//                 return "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_hurt";
//             }
//             return "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_hurt_flying";
//         }
//     }
//     public override string DeathSfx
//     {
//         get
//         {
//             if (!IsFlying)
//             {
//                 return "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_die";
//             }
//             return "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_die_flying";
//         }
//     }
//     private bool IsFlying
//     {
//         get
//         {
//             return _isFlying;
//         }
//         set
//         {
//             AssertMutable();
//             _isFlying = value;
//         }
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         if (IsFlying)
//         {
//             SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_fly_loop");
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("MAGISTRATE_SCRUTINY", MagistrateScrutinyMove, new SingleAttackIntent(ScrutinyDamage));
//         MoveState moveState2 = new MoveState("PECK_ASSAULT", PeckAssaultMove, new MultiAttackIntent(PeckAssaultDamage, 6));
//         MoveState moveState3 = new MoveState("JUDICIAL_FLIGHT", JudicialFlightMove, new BuffIntent());
//         MoveState moveState4 = new MoveState("VERDICT", VerdictMove, new SingleAttackIntent(VerdictDamage), new DebuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task MagistrateScrutinyMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ScrutinyDamage).FromMonster(this).WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_attack_peck")
//             .WithAttackerAnim("Attack", 0.5f)
//             .WithHitFx("vfx/vfx_gaze")
//             .Execute(null);
//     }
//     private async Task PeckAssaultMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PeckAssaultDamage).WithHitCount(6).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_attack_peck")
//             .OnlyPlayAnimOnce()
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task JudicialFlightMove(IReadOnlyList<Creature> targets)
//     {
//         IsFlying = true;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_take_off");
//         await CreatureCmd.TriggerAnim(Creature, "TakeOff", 0f);
//         await Cmd.Wait(1.25f);
//         await PowerCmd.Apply<SoarPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         SfxCmd.PlayLoop(Creature, "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_fly_loop");
//     }
//     private async Task VerdictMove(IReadOnlyList<Creature> targets)
//     {
//         IsFlying = false;
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_fly_loop");
//         await DamageCmd.Attack(VerdictDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithHitFx("vfx/vfx_attack_slash", "event:/sfx/enemy/enemy_attacks/owl_magistrate/owl_magistrate_attack_dive")
//             .Execute(null);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, 4m, Creature, null);
//         await PowerCmd.Remove<SoarPower>(Creature);
//         await Cmd.Wait(1f);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack_peck");
//         AnimState animState3 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState4 = new AnimState("take_off");
//         AnimState animState5 = new AnimState("fly_loop", isLooping: true)
//         {
//             BoundsContainer = "FlyingBounds"
//         };
//         AnimState animState6 = new AnimState("attack_dive")
//         {
//             BoundsContainer = "IdleBounds"
//         };
//         AnimState animState7 = new AnimState("hurt_flying");
//         AnimState state2 = new AnimState("die_flying");
//         animState.AddBranch("Attack", animState2);
//         animState.AddBranch("Hit", animState3);
//         animState.AddBranch("Dead", state);
//         animState2.NextState = animState;
//         animState2.AddBranch("Hit", animState3);
//         animState2.AddBranch("Dead", state);
//         animState3.NextState = animState;
//         animState3.AddBranch("Attack", animState2);
//         animState3.AddBranch("Dead", state);
//         animState3.AddBranch("Hit", animState3);
//         animState4.NextState = animState5;
//         animState4.AddBranch("Hit", animState7);
//         animState4.AddBranch("Dead", state2);
//         animState5.AddBranch("Attack", animState6);
//         animState5.AddBranch("Hit", animState7);
//         animState5.AddBranch("Dead", state2);
//         animState7.NextState = animState5;
//         animState7.AddBranch("Attack", animState6);
//         animState7.AddBranch("Dead", state2);
//         animState6.NextState = animState;
//         animState6.AddBranch("Attack", animState2);
//         animState6.AddBranch("Dead", state);
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("TakeOff", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct OwlMagistrate;

const PECK_ASSAULT_REPEAT: i32 = 6;
const VERDICT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 36, 33);
const SCRUTINY_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 16);
const PECK_ASSAULT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 4);
// DROPPED: IsFlying / _isFlying: only selects sound effects and animations.

impl Hooks<CreatureId> for OwlMagistrate {}

impl MonsterBehavior for OwlMagistrate {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let scrutiny = b.mv("MAGISTRATE_SCRUTINY", magistrate_scrutiny_move, vec![Intent::SingleAttack(SCRUTINY_DAMAGE.into())]);
            let peck_assault = b.mv("PECK_ASSAULT", peck_assault_move, vec![Intent::MultiAttack(PECK_ASSAULT_DAMAGE.into(), PECK_ASSAULT_REPEAT.into())]);
            let judicial_flight = b.mv("JUDICIAL_FLIGHT", judicial_flight_move, vec![Intent::Buff]);
            let verdict = b.mv("VERDICT", verdict_move, vec![Intent::SingleAttack(VERDICT_DAMAGE.into()), Intent::Debuff]);
            b.follow(scrutiny, peck_assault);
            b.follow(peck_assault, judicial_flight);
            b.follow(judicial_flight, verdict);
            b.follow(verdict, scrutiny);
            b.initial(scrutiny);
        })
    }
}

fn magistrate_scrutiny_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SCRUTINY_DAMAGE))
}

fn peck_assault_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PECK_ASSAULT_DAMAGE), PECK_ASSAULT_REPEAT)
}

fn judicial_flight_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::SoarPower, me, Dec::ONE, Some(me), None)?;
    Ok(())
}

fn verdict_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(VERDICT_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, Dec::from_i32(4), Some(me), None)?;
    PowerCmd::remove_by_id(cx, me, PowerId::SoarPower)?;
    Ok(())
}
