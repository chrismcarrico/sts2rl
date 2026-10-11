// PORT-STATUS: done
//! `SkulkingColony` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SkulkingColony.cs`
//
// Other overrides: HasPhobiaSpineSkin, HurtSfx, MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SkulkingColony : MonsterModel
// {
//     private const string _attackDoubleTrigger = "AttackDouble";
//     private const string _attackBuffTrigger = "AttackBuff";
//     private const string _attackHeavyTrigger = "AttackHeavy";
//     private const string _kickSfx = "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_kick";
//     private const string _spinSfx = "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_spin";
//     private const string _slapSfx = "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_slap";
//     private const string _thrustSfx = "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_thrust";
//     protected override bool HasPhobiaSpineSkin => true;
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_hurt";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 80, 75);
//     public override int MaxInitialHp => MinInitialHp;
//     private int InertiaDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 9);
//     private int ZoomDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     private int PiercingStabsDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int PiercingStabsRepeat => 2;
//     private int InertiaStrengthGain => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 2);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<HardenedShellPower>(new ThrowingPlayerChoiceContext(), Creature, 20m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("ZOOM_MOVE", ZoomMove, new SingleAttackIntent(ZoomDamage));
//         MoveState moveState2 = new MoveState("ZOOM_MOVE_2", ZoomMove, new SingleAttackIntent(ZoomDamage));
//         MoveState moveState3 = new MoveState("INERTIA_MOVE", InertiaMove, new SingleAttackIntent(InertiaDamage), new BuffIntent());
//         MoveState moveState4 = new MoveState("PIERCING_STABS_MOVE", PiercingStabsMove, new MultiAttackIntent(PiercingStabsDamage, PiercingStabsRepeat));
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
//     private async Task InertiaMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(InertiaDamage).FromMonster(this).WithAttackerAnim("AttackBuff", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_thrust")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, InertiaStrengthGain, Creature, null);
//     }
//     private async Task PiercingStabsMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PiercingStabsDamage).WithHitCount(PiercingStabsRepeat).OnlyPlayAnimOnce()
//             .FromMonster(this)
//             .WithAttackerAnim("AttackDouble", 0.45f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_spin")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task ZoomMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ZoomDamage).FromMonster(this).WithAttackerAnim("AttackHeavy", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/skulking_colony/skulking_colony_kick")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack_buff");
//         AnimState animState4 = new AnimState("attack_heavy");
//         AnimState animState5 = new AnimState("attack_double");
//         AnimState animState6 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState6.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("AttackBuff", animState3);
//         creatureAnimator.AddAnyState("AttackHeavy", animState4);
//         creatureAnimator.AddAnyState("AttackDouble", animState5);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState6);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SkulkingColony;

const INERTIA_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 9);
const ZOOM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);
const PIERCING_STABS_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const PIERCING_STABS_REPEAT: i32 = 2;
const INERTIA_STRENGTH_GAIN: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 2);

impl Hooks<CreatureId> for SkulkingColony {}

impl MonsterBehavior for SkulkingColony {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let zoom = b.mv("ZOOM_MOVE", zoom_move, vec![Intent::SingleAttack(ZOOM_DAMAGE.into())]);
            let zoom2 = b.mv("ZOOM_MOVE_2", zoom_move, vec![Intent::SingleAttack(ZOOM_DAMAGE.into())]);
            let inertia = b.mv("INERTIA_MOVE", inertia_move, vec![Intent::SingleAttack(INERTIA_DAMAGE.into()), Intent::Buff]);
            let piercing_stabs =
                b.mv("PIERCING_STABS_MOVE", piercing_stabs_move, vec![Intent::MultiAttack(PIERCING_STABS_DAMAGE.into(), PIERCING_STABS_REPEAT.into())]);
            b.follow(zoom, zoom2);
            b.follow(zoom2, inertia);
            b.follow(inertia, piercing_stabs);
            b.follow(piercing_stabs, zoom);
            b.initial(zoom);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::HardenedShellPower, me, dec!(20), Some(me), None)?;
        Ok(())
    }
}

fn inertia_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(INERTIA_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(INERTIA_STRENGTH_GAIN)), Some(me), None)?;
    Ok(())
}

fn piercing_stabs_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(PIERCING_STABS_DAMAGE))).with_hit_count(PIERCING_STABS_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}

fn zoom_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(ZOOM_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}
