// PORT-STATUS: done
//! `PunchConstruct` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/PunchConstruct.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class PunchConstruct : MonsterModel
// {
//     private const string _attackDoubleTrigger = "DoubleAttack";
//     private bool _startsWithFastPunch;
//     private int _startingHpReduction;
//     private const string _attackSingleSfx = "event:/sfx/enemy/enemy_attacks/punch_construct/punch_construct_attack_single";
//     private const string _attackDoubleSfx = "event:/sfx/enemy/enemy_attacks/punch_construct/punch_construct_attack_double";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/punch_construct/punch_construct_buff";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 60, 55);
//     public override int MaxInitialHp => MinInitialHp;
//     private int StrongPunchDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     private int FastPunchDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     private int FastPunchRepeat => 2;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public bool StartsWithFastPunch
//     {
//         get
//         {
//             return _startsWithFastPunch;
//         }
//         set
//         {
//             AssertMutable();
//             _startsWithFastPunch = value;
//         }
//     }
//     public int StartingHpReduction
//     {
//         get
//         {
//             return _startingHpReduction;
//         }
//         set
//         {
//             AssertMutable();
//             _startingHpReduction = value;
//         }
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         if (StartingHpReduction > 0)
//         {
//             Creature.SetCurrentHpInternal(Math.Max(1, Creature.CurrentHp - StartingHpReduction));
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("READY_MOVE", ReadyMove, new DefendIntent());
//         MoveState moveState2 = new MoveState("STRONG_PUNCH_MOVE", StrongPunchMove, new SingleAttackIntent(StrongPunchDamage));
//         MoveState moveState3 = (MoveState)(moveState.FollowUpState = new MoveState("FAST_PUNCH_MOVE", FastPunchMove, new MultiAttackIntent(FastPunchDamage, FastPunchRepeat), new DebuffIntent()));
//         moveState3.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState3);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, StartsWithFastPunch ? moveState3 : moveState);
//     }
//     private async Task ReadyMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/punch_construct/punch_construct_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.8f);
//         await CreatureCmd.GainBlock(Creature, 10m, ValueProp.Move, null);
//     }
//     private async Task StrongPunchMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StrongPunchDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/punch_construct/punch_construct_attack_single")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task FastPunchMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(FastPunchDamage).WithHitCount(FastPunchRepeat).FromMonster(this)
//             .WithAttackerAnim("DoubleAttack", 0.2f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/punch_construct/punch_construct_attack_double")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack_double");
//         AnimState animState3 = new AnimState("block");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState2.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("DoubleAttack", animState2);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PunchConstruct;

/// `_startsWithFastPunch` (set by whoever spawns the construct).
pub const STARTS_WITH_FAST_PUNCH: usize = 0;
/// `_startingHpReduction` (set by whoever spawns the construct).
pub const STARTING_HP_REDUCTION: usize = 1;

const STRONG_PUNCH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);
const FAST_PUNCH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
const FAST_PUNCH_REPEAT: i32 = 2;

impl Hooks<CreatureId> for PunchConstruct {}

fn build(b: &mut GraphBuilder, starts_with_fast_punch: bool) {
    let ready = b.mv("READY_MOVE", ready_move, vec![Intent::Defend]);
    let strong_punch = b.mv("STRONG_PUNCH_MOVE", strong_punch_move, vec![Intent::SingleAttack(STRONG_PUNCH_DAMAGE.into())]);
    let fast_punch = b.mv("FAST_PUNCH_MOVE", fast_punch_move, vec![Intent::MultiAttack(FAST_PUNCH_DAMAGE.into(), FAST_PUNCH_REPEAT.into()), Intent::Debuff]);
    b.follow(ready, fast_punch);
    b.follow(fast_punch, strong_punch);
    b.follow(strong_punch, ready);
    b.initial(if starts_with_fast_punch { fast_punch } else { ready });
}

impl MonsterBehavior for PunchConstruct {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        if g.monster(me).state[STARTS_WITH_FAST_PUNCH] != 0 {
            graph!(|b| { build(b, true) })
        } else {
            graph!(|b| { build(b, false) })
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, dec!(1), Some(me), None)?;
        let reduction = cx.monster(me).state[STARTING_HP_REDUCTION];
        if reduction > 0 {
            let hp = (cx.creature(me).hp - reduction).max(1);
            CreatureCmd::set_current_hp_internal(cx.g, me, Dec::from_i32(hp));
        }
        Ok(())
    }
}

fn ready_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::gain_block(cx, me, dec!(10), ValueProp::MOVE, None)?;
    Ok(())
}

fn strong_punch_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(STRONG_PUNCH_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn fast_punch_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(FAST_PUNCH_DAMAGE))).with_hit_count(FAST_PUNCH_REPEAT).from_monster(me).execute(cx)?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, dec!(1), Some(me), None)?;
    Ok(())
}
