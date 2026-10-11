// PORT-STATUS: done
//! `Inklet` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Inklet.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, HurtSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Inklet : MonsterModel
// {
//     private const string _piercingGazeMove = "PIERCING_GAZE_MOVE";
//     private const string _attackTripleTrigger = "TRIPLE_ATTACK";
//     private const int _whirlwindRepeat = 3;
//     private bool _middleInklet;
//     private const string _attackTripleSfx = "event:/sfx/enemy/enemy_attacks/inklet/inklet_attack_triple";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 12, 11);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 18, 17);
//     private int JabDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int WhirlwindDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     private int PiercingGazeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     public bool MiddleInklet
//     {
//         get
//         {
//             return _middleInklet;
//         }
//         set
//         {
//             AssertMutable();
//             _middleInklet = value;
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/inklet/inklet_hurt";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SlipperyPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("JAB_MOVE", JabMove, new SingleAttackIntent(JabDamage));
//         MoveState moveState2 = new MoveState("WHIRLWIND_MOVE", WhirlwindMove, new MultiAttackIntent(WhirlwindDamage, 3));
//         MoveState moveState3 = new MoveState("PIERCING_GAZE_MOVE", PiercingGazeMove, new SingleAttackIntent(PiercingGazeDamage));
//         RandomBranchState randomBranchState = new RandomBranchState("INIT_RAND");
//         RandomBranchState randomBranchState2 = (RandomBranchState)(moveState2.FollowUpState = (moveState3.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState, 2, 1f);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat, 1f);
//         randomBranchState2.AddBranch(moveState3, MoveRepeatType.CannotRepeat, 1f);
//         randomBranchState2.AddBranch(moveState2, MoveRepeatType.CannotRepeat, 1f);
//         moveState.FollowUpState = randomBranchState2;
//         moveState2.FollowUpState = moveState;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState3);
//         list.Add(moveState2);
//         list.Add(randomBranchState2);
//         MoveState initialState = (_middleInklet ? moveState2 : moveState);
//         return new MonsterMoveStateMachine(list, initialState);
//     }
//     private async Task JabMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(JabDamage).FromMonster(this).WithAttackerAnim("Attack", 0.75f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task WhirlwindMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(WhirlwindDamage).WithHitCount(3).FromMonster(this)
//             .WithAttackerAnim("TRIPLE_ATTACK", 0.3f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/inklet/inklet_attack_triple")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task PiercingGazeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PiercingGazeDamage).FromMonster(this).WithAttackerAnim("Attack", 0.75f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_fast");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState5.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("TRIPLE_ATTACK", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "PIERCING_GAZE_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::{attack, multi_attack};

pub struct Inklet;

/// `_middleInklet` (set by the encounter).
pub const MIDDLE_INKLET: usize = 0;

const JAB_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const WHIRLWIND_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);
const PIERCING_GAZE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);
/// `_whirlwindRepeat`
const WHIRLWIND_REPEAT: i32 = 3;

impl Hooks<CreatureId> for Inklet {}

fn build(b: &mut GraphBuilder, middle_inklet: bool) {
    let jab = b.mv("JAB_MOVE", jab_move, vec![Intent::SingleAttack(JAB_DAMAGE.into())]);
    let whirlwind = b.mv("WHIRLWIND_MOVE", whirlwind_move, vec![Intent::MultiAttack(WHIRLWIND_DAMAGE.into(), WHIRLWIND_REPEAT.into())]);
    let piercing_gaze = b.mv("PIERCING_GAZE_MOVE", piercing_gaze_move, vec![Intent::SingleAttack(PIERCING_GAZE_DAMAGE.into())]);
    // The C# also builds an "INIT_RAND" state (Jab x2 / Whirlwind) that nothing leads to and that is not in the state list.
    let rand = b.random("RAND");
    b.branch(rand, piercing_gaze, MoveRepeatType::CannotRepeat, 1.0);
    b.branch(rand, whirlwind, MoveRepeatType::CannotRepeat, 1.0);
    b.follow(jab, rand);
    b.follow(whirlwind, jab);
    b.follow(piercing_gaze, jab);
    b.initial(if middle_inklet { whirlwind } else { jab });
}

impl MonsterBehavior for Inklet {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        if g.monster(me).state[MIDDLE_INKLET] != 0 {
            graph!(|b| { build(b, true) })
        } else {
            graph!(|b| { build(b, false) })
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::SlipperyPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
}

fn jab_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(JAB_DAMAGE))
}

fn whirlwind_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(WHIRLWIND_DAMAGE), WHIRLWIND_REPEAT)
}

fn piercing_gaze_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(PIERCING_GAZE_DAMAGE))
}
