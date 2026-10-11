// PORT-STATUS: done
//! `Nibbit` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Nibbit.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Nibbit : MonsterModel
// {
//     private const string _sliceMove = "SLICE_MOVE";
//     private bool _isFront;
//     private bool _isAlone;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 44, 42);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 48, 46);
//     private int ButtDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 12);
//     private int SliceBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 6, 5);
//     private int SliceDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private int HissStrengthGain => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/nibbit/nibbit_die";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     public bool IsFront
//     {
//         get
//         {
//             return _isFront;
//         }
//         set
//         {
//             AssertMutable();
//             _isFront = value;
//         }
//     }
//     public bool IsAlone
//     {
//         get
//         {
//             return _isAlone;
//         }
//         set
//         {
//             AssertMutable();
//             _isAlone = value;
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BUTT_MOVE", ButtMove, new SingleAttackIntent(ButtDamage));
//         MoveState moveState2 = new MoveState("SLICE_MOVE", SliceMove, new SingleAttackIntent(SliceDamage), new DefendIntent());
//         MoveState moveState3 = new MoveState("HISS_MOVE", HissMove, new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("INIT_MOVE");
//         if (_isAlone)
//         {
//             conditionalBranchState.AddState(moveState, () => ((Nibbit)Creature.Monster).IsAlone);
//         }
//         else
//         {
//             conditionalBranchState.AddState(moveState3, () => !((Nibbit)Creature.Monster).IsFront);
//             conditionalBranchState.AddState(moveState2, () => ((Nibbit)Creature.Monster).IsFront);
//         }
//         moveState2.FollowUpState = moveState3;
//         moveState.FollowUpState = moveState2;
//         moveState3.FollowUpState = moveState;
//         list.Add(conditionalBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, conditionalBranchState);
//     }
//     private async Task ButtMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ButtDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SliceMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SliceDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, SliceBlock, ValueProp.Move, null);
//     }
//     private async Task HissMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, HissStrengthGain, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hiss");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "SLICE_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Nibbit;

/// `_isFront` (set by the encounter).
pub const IS_FRONT: usize = 0;
/// `_isAlone` (set by the encounter).
pub const IS_ALONE: usize = 1;

const BUTT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 12);
const SLICE_BLOCK: AscValue = AscValue::new(Ascension::ToughEnemies, 6, 5);
const SLICE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const HISS_STRENGTH_GAIN: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);

impl Hooks<CreatureId> for Nibbit {}

fn is_alone(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[IS_ALONE] != 0
}
fn is_front(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[IS_FRONT] != 0
}
fn is_not_front(g: &Game, me: CreatureId) -> bool {
    !is_front(g, me)
}

fn build(b: &mut GraphBuilder, alone: bool) {
    let butt = b.mv("BUTT_MOVE", butt_move, vec![Intent::SingleAttack(BUTT_DAMAGE.into())]);
    let slice = b.mv("SLICE_MOVE", slice_move, vec![Intent::SingleAttack(SLICE_DAMAGE.into()), Intent::Defend]);
    let hiss = b.mv("HISS_MOVE", hiss_move, vec![Intent::Buff]);
    let init = b.conditional("INIT_MOVE");
    if alone {
        b.cond(init, butt, is_alone);
    } else {
        b.cond(init, hiss, is_not_front);
        b.cond(init, slice, is_front);
    }
    b.follow(slice, hiss);
    b.follow(butt, slice);
    b.follow(hiss, butt);
    b.initial(init);
}

impl MonsterBehavior for Nibbit {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        if is_alone(g, me) {
            graph!(|b| { build(b, true) })
        } else {
            graph!(|b| { build(b, false) })
        }
    }
}

fn butt_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(BUTT_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn slice_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SLICE_DAMAGE))).from_monster(me).execute(cx)?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(SLICE_BLOCK)), ValueProp::MOVE, None)?;
    Ok(())
}

fn hiss_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(HISS_STRENGTH_GAIN)), Some(me), None)?;
    Ok(())
}
