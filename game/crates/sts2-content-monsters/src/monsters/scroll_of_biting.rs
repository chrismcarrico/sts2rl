// PORT-STATUS: done
//! `ScrollOfBiting` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/ScrollOfBiting.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, HasDeathSfx, DeathSfx, SetupSkins, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class ScrollOfBiting : MonsterModel
// {
//     private static readonly string[] _skinOptions = new string[2] { "skin1", "skin2" };
//     private const int _chewRepeat = 2;
//     private const int _buffAmt = 2;
//     private int _starterMoveIdx;
//     private const string _attackDoubleTrigger = "ATTACK_DOUBLE";
//     public const string biteSfx = "event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_bite";
//     public const string biteDoubleSfx = "event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_bite_double";
//     public const string buffSfx = "event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_buff";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 33, 30);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 39, 37);
//     private int ChompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     private int ChewDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override bool HasDeathSfx => true;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_die";
//     public int StarterMoveIdx
//     {
//         get
//         {
//             return _starterMoveIdx;
//         }
//         set
//         {
//             AssertMutable();
//             _starterMoveIdx = value;
//         }
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkin megaSkin = spine.NewSkin("custom-skin");
//         MegaSkeletonDataResource data = skeleton.GetData();
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_skinOptions)));
//         skeleton.SetSkin(megaSkin);
//         skeleton.SetSlotsToSetupPose();
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<PaperCutsPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CHOMP", ChompMove, new SingleAttackIntent(ChompDamage));
//         MoveState moveState2 = new MoveState("CHEW", ChewState, new MultiAttackIntent(ChewDamage, 2));
//         MoveState moveState3 = new MoveState("MORE_TEETH", MoreTeethMove, new BuffIntent());
//         RandomBranchState randomBranchState = new RandomBranchState("rand");
//         moveState.FollowUpState = moveState3;
//         moveState2.FollowUpState = randomBranchState;
//         moveState3.FollowUpState = moveState2;
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState2, 2);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         return (StarterMoveIdx % 3) switch
//         {
//             0 => new MonsterMoveStateMachine(list, moveState),
//             1 => new MonsterMoveStateMachine(list, moveState2),
//             _ => new MonsterMoveStateMachine(list, moveState3),
//         };
//     }
//     private async Task ChompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ChompDamage).FromMonster(this).WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_bite")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task ChewState(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ChewDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("ATTACK_DOUBLE", 0.2f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_bite_double")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task MoreTeethMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/scroll_of_biting/scroll_of_biting_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.8f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_double");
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
//         creatureAnimator.AddAnyState("ATTACK_DOUBLE", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct ScrollOfBiting;

/// `StarterMoveIdx` (set by the encounters).
pub const STARTER_MOVE_IDX: usize = 0;

const CHEW_REPEAT: i32 = 2;
const BUFF_AMT: i32 = 2;
const CHOMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);
const CHEW_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);

impl Hooks<CreatureId> for ScrollOfBiting {}

fn build(b: &mut GraphBuilder, starter: i32) {
    let chomp = b.mv("CHOMP", chomp_move, vec![Intent::SingleAttack(CHOMP_DAMAGE.into())]);
    let chew = b.mv("CHEW", chew_state, vec![Intent::MultiAttack(CHEW_DAMAGE.into(), CHEW_REPEAT.into())]);
    let more_teeth = b.mv("MORE_TEETH", more_teeth_move, vec![Intent::Buff]);
    let rand = b.random("rand");
    b.follow(chomp, more_teeth);
    b.follow(chew, rand);
    b.follow(more_teeth, chew);
    // AddBranch(state, MoveRepeatType.CannotRepeat); AddBranch(state, maxRepeats: 2)
    b.branch(rand, chomp, MoveRepeatType::CannotRepeat, 1.0);
    b.branch_times(rand, chew, 2, 1.0);
    match starter {
        0 => b.initial(chomp),
        1 => b.initial(chew),
        _ => b.initial(more_teeth),
    }
}

impl MonsterBehavior for ScrollOfBiting {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        match g.monster(me).state[STARTER_MOVE_IDX] % 3 {
            0 => graph!(|b| { build(b, 0) }),
            1 => graph!(|b| { build(b, 1) }),
            _ => graph!(|b| { build(b, 2) }),
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::PaperCutsPower, me, Dec::from_i32(2), Some(me), None)?;
        Ok(())
    }
}

fn chomp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(CHOMP_DAMAGE))
}

fn chew_state(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(CHEW_DAMAGE), CHEW_REPEAT)
}

fn more_teeth_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(BUFF_AMT), Some(me), None)?;
    Ok(())
}
