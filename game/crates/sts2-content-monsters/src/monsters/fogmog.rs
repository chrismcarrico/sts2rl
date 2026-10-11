// PORT-STATUS: done
//! `Fogmog` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Fogmog.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Fogmog : MonsterModel
// {
//     private const string _swipeRandomMove = "SWIPE_RANDOM_MOVE";
//     private const string _headbuttMove = "HEADBUTT_MOVE";
//     private const string _summonTrigger = "Summon";
//     private const string _sporesSfx = "event:/sfx/enemy/enemy_attacks/fogmog/fogmog_summon";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 78, 74);
//     public override int MaxInitialHp => MinInitialHp;
//     private int SwipeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int HeadbuttDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Plant;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("ILLUSION_MOVE", IllusionMove, new SummonIntent());
//         MoveState moveState2 = new MoveState("SWIPE_MOVE", SwipeMove, new SingleAttackIntent(SwipeDamage), new BuffIntent());
//         MoveState moveState3 = new MoveState("SWIPE_RANDOM_MOVE", SwipeMove, new SingleAttackIntent(SwipeDamage), new BuffIntent());
//         MoveState moveState4 = new MoveState("HEADBUTT_MOVE", HeadbuttMove, new SingleAttackIntent(HeadbuttDamage));
//         RandomBranchState randomBranchState = new RandomBranchState("BRANCH");
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CannotRepeat, () => 0.4f);
//         randomBranchState.AddBranch(moveState4, MoveRepeatType.CannotRepeat, () => 0.6f);
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = randomBranchState;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task IllusionMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/fogmog/fogmog_summon");
//         await CreatureCmd.TriggerAnim(Creature, "Summon", 0.75f);
//         if (CombatState.IsLiveCombat())
//         {
//             await CreatureCmd.Add<EyeWithTeeth>(CombatState, "illusion");
//         }
//     }
//     private async Task SwipeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SwipeDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     private async Task HeadbuttMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HeadbuttDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("summon");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         creatureAnimator.AddAnyState("Summon", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         if (moveStateId != "SWIPE_RANDOM_MOVE")
//         {
//             return moveStateId != "HEADBUTT_MOVE";
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct Fogmog;

const SWIPE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const HEADBUTT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);

impl Hooks<CreatureId> for Fogmog {}

impl MonsterBehavior for Fogmog {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let illusion = b.mv("ILLUSION_MOVE", illusion_move, vec![Intent::Summon]);
            let swipe = b.mv("SWIPE_MOVE", swipe_move, vec![Intent::SingleAttack(SWIPE_DAMAGE.into()), Intent::Buff]);
            let swipe_random = b.mv("SWIPE_RANDOM_MOVE", swipe_move, vec![Intent::SingleAttack(SWIPE_DAMAGE.into()), Intent::Buff]);
            let headbutt = b.mv("HEADBUTT_MOVE", headbutt_move, vec![Intent::SingleAttack(HEADBUTT_DAMAGE.into())]);
            let branch = b.random("BRANCH");
            b.branch(branch, swipe_random, MoveRepeatType::CannotRepeat, 0.4);
            b.branch(branch, headbutt, MoveRepeatType::CannotRepeat, 0.6);
            b.follow(illusion, swipe);
            b.follow(swipe, branch);
            b.follow(swipe_random, headbutt);
            b.follow(headbutt, swipe);
            b.initial(illusion);
        })
    }
}

fn illusion_move(cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    // FogmogNormal.illusionSlot
    CreatureCmd::add(cx, MonsterId::EyeWithTeeth, Some("illusion"))?;
    Ok(())
}

fn swipe_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SWIPE_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::ONE, Some(me), None)?;
    Ok(())
}

fn headbutt_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(HEADBUTT_DAMAGE))
}
