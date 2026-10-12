// PORT-STATUS: done
//! `InfestedPrism` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/InfestedPrism.cs`
//
// Other overrides: DeathSfx, AttackSfx, MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class InfestedPrism : MonsterModel
// {
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_buff";
//     private const string _attackDefendSfx = "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_attack_defend";
//     private const string _attackSpinSfx = "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_attack_spin";
//     private const string _attackBlockTrigger = "AttackBlock";
//     private const string _attackDoubleTrigger = "AttackDouble";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_die";
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_attack";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 171, 161);
//     public override int MaxInitialHp => MinInitialHp;
//     private int JabDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 15);
//     private int VitalSparkAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     private int PulsateDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 10, 8);
//     private int PulsateBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 22, 20);
//     private int RadiateDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 11);
//     private int RadiateBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 11);
//     private int WhirlwindDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     private int WhirlwindRepeat => 3;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<VitalSparkPower>(new ThrowingPlayerChoiceContext(), Creature, VitalSparkAmount, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("JAB_MOVE", JabMove, new SingleAttackIntent(JabDamage));
//         MoveState moveState2 = new MoveState("RADIATE_MOVE", RadiateMove, new SingleAttackIntent(RadiateDamage), new DefendIntent());
//         MoveState moveState3 = new MoveState("WHIRLWIND_MOVE", WhirlwindMove, new MultiAttackIntent(WhirlwindDamage, WhirlwindRepeat));
//         MoveState moveState4 = new MoveState("PULSATE_MOVE", PulsateMove, new SingleAttackIntent(PulsateDamage), new BuffIntent(), new DefendIntent());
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
//     private async Task JabMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(JabDamage).FromMonster(this).WithAttackerAnim("Attack", 0.1f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task RadiateMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(RadiateDamage).FromMonster(this).WithAttackerAnim("AttackBlock", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_attack_defend")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, RadiateBlock, ValueProp.Move, null);
//     }
//     private async Task WhirlwindMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(WhirlwindDamage).WithHitCount(WhirlwindRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackDouble", 0.2f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_attack_spin")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task PulsateMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PulsateDamage).FromMonster(this).WithAttackerAnim("AttackBlock", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/infested_prisms/infested_prisms_attack_defend")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, PulsateBlock, ValueProp.Move, null);
//         await PowerCmd.Apply<VitalSparkPower>(new ThrowingPlayerChoiceContext(), Creature, VitalSparkAmount, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_block");
//         AnimState animState5 = new AnimState("attack_double");
//         AnimState animState6 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState6.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState6);
//         creatureAnimator.AddAnyState("AttackBlock", animState4);
//         creatureAnimator.AddAnyState("AttackDouble", animState5);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct InfestedPrism;

const JAB_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 15);
const VITAL_SPARK_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);
const PULSATE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 10, 8);
const PULSATE_BLOCK: AscValue = AscValue::new(Ascension::ToughEnemies, 22, 20);
const RADIATE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 11);
const RADIATE_BLOCK: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 11);
const WHIRLWIND_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
const WHIRLWIND_REPEAT: i32 = 3;

impl Hooks<CreatureId> for InfestedPrism {}

impl MonsterBehavior for InfestedPrism {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let jab = b.mv("JAB_MOVE", jab_move, vec![Intent::SingleAttack(JAB_DAMAGE.into())]);
            let radiate = b.mv("RADIATE_MOVE", radiate_move, vec![Intent::SingleAttack(RADIATE_DAMAGE.into()), Intent::Defend]);
            let whirlwind = b.mv("WHIRLWIND_MOVE", whirlwind_move, vec![Intent::MultiAttack(WHIRLWIND_DAMAGE.into(), WHIRLWIND_REPEAT.into())]);
            let pulsate = b.mv("PULSATE_MOVE", pulsate_move, vec![Intent::SingleAttack(PULSATE_DAMAGE.into()), Intent::Buff, Intent::Defend]);
            b.follow(jab, radiate);
            b.follow(radiate, whirlwind);
            b.follow(whirlwind, pulsate);
            b.follow(pulsate, jab);
            b.initial(jab);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::VitalSparkPower, me, Dec::from_i32(cx.asc(VITAL_SPARK_AMOUNT)), Some(me), None)?;
        Ok(())
    }
}

fn jab_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(JAB_DAMAGE), 1)
}

fn radiate_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(RADIATE_DAMAGE), 1)?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(RADIATE_BLOCK)), ValueProp::MOVE, None)?;
    Ok(())
}

fn whirlwind_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(WHIRLWIND_DAMAGE), WHIRLWIND_REPEAT)
}

fn pulsate_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PULSATE_DAMAGE), 1)?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(PULSATE_BLOCK)), ValueProp::MOVE, None)?;
    PowerCmd::apply(cx, PowerId::VitalSparkPower, me, Dec::from_i32(cx.asc(VITAL_SPARK_AMOUNT)), Some(me), None)?;
    Ok(())
}
