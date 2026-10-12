// PORT-STATUS: done
//! `BowlbugRock` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/BowlbugRock.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, AttackSfx, TakeDamageSfxType, SetupSkins, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator, GenerateBestiaryMoveList
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class BowlbugRock : MonsterModel
// {
//     private const string _dizzyMove = "DIZZY_MOVE";
//     private const string _stunTrigger = "Stun";
//     private const string _wakeUpTrigger = "Unstun";
//     private bool _isOffBalance;
//     private const string _stunSfx = "event:/sfx/enemy/enemy_attacks/workbug_rock/workbug_rock_stun";
//     private const string _spineSkin = "rock";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 46, 45);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 49, 48);
//     public static int HeadbuttDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 15);
//     public bool IsOffBalance
//     {
//         get
//         {
//             return _isOffBalance;
//         }
//         set
//         {
//             AssertMutable();
//             _isOffBalance = value;
//         }
//     }
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/workbug_rock/workbug_rock_die";
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/workbug_rock/workbug_rock_attack";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Insect;
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         skeleton.SetSkin(skeleton.GetData().FindSkin("rock"));
//         skeleton.SetSlotsToSetupPose();
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<ImbalancedPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("HEADBUTT_MOVE", HeadbuttMove, new SingleAttackIntent(HeadbuttDamage));
//         MoveState moveState2 = new MoveState("DIZZY_MOVE", DizzyMove, new StunIntent());
//         ConditionalBranchState conditionalBranchState = (ConditionalBranchState)(moveState.FollowUpState = new ConditionalBranchState("POST_HEADBUTT"));
//         moveState2.FollowUpState = moveState;
//         conditionalBranchState.AddState(moveState2, () => IsOffBalance);
//         conditionalBranchState.AddState(moveState, () => !IsOffBalance);
//         list.Add(moveState2);
//         list.Add(conditionalBranchState);
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task HeadbuttMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HeadbuttDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         if (IsOffBalance)
//         {
//             await Stun();
//         }
//     }
//     private async Task Stun()
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/workbug_rock/workbug_rock_stun");
//         await CreatureCmd.TriggerAnim(Creature, "Stun", 0.6f);
//         await CreatureCmd.Stun(Creature, DizzyMove);
//     }
//     private async Task DizzyMove(IReadOnlyList<Creature> targets)
//     {
//         IsOffBalance = false;
//         await CreatureCmd.TriggerAnim(Creature, "Unstun", 0.6f);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("headbutt");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState animState5 = new AnimState("hurt_stunned");
//         AnimState animState6 = new AnimState("wake_up");
//         AnimState state = new AnimState("die");
//         AnimState animState7 = new AnimState("stun");
//         AnimState nextState = new AnimState("stunned_loop", isLooping: true);
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState3.NextState = animState;
//         animState7.NextState = nextState;
//         animState5.NextState = nextState;
//         animState6.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Hit", animState4, () => !IsOffBalance);
//         creatureAnimator.AddAnyState("Hit", animState5, () => IsOffBalance);
//         creatureAnimator.AddAnyState("Stun", animState7);
//         creatureAnimator.AddAnyState("Unstun", animState6);
//         return creatureAnimator;
//     }
//     public override List<BestiaryMonsterMove> GenerateBestiaryMoveList(NCreatureVisuals? creatureVisuals)
//     {
//         List<BestiaryMonsterMove> list = base.GenerateBestiaryMoveList(creatureVisuals);
//         list.Insert(1, BestiaryMonsterMove.FromStun(Stun));
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;
use sts2_core::shared::hive::BOWLBUG_ROCK_DIZZY_MOVE;

pub struct BowlbugRock;

/// `_isOffBalance` (set by `ImbalancedPower`).
pub use sts2_core::shared::hive::BOWLBUG_ROCK_IS_OFF_BALANCE as IS_OFF_BALANCE;

pub const HEADBUTT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 15);

impl Hooks<CreatureId> for BowlbugRock {}

fn is_off_balance(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[IS_OFF_BALANCE] != 0
}
fn is_not_off_balance(g: &Game, me: CreatureId) -> bool {
    !is_off_balance(g, me)
}

impl MonsterBehavior for BowlbugRock {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let headbutt = b.mv("HEADBUTT_MOVE", headbutt_move, vec![Intent::SingleAttack(HEADBUTT_DAMAGE.into())]);
            let dizzy = b.mv("DIZZY_MOVE", dizzy_move, vec![Intent::Stun]);
            let post = b.conditional("POST_HEADBUTT");
            b.follow(headbutt, post);
            b.follow(dizzy, headbutt);
            b.cond(post, dizzy, is_off_balance);
            b.cond(post, headbutt, is_not_off_balance);
            b.initial(headbutt);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::ImbalancedPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
}

fn headbutt_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(HEADBUTT_DAMAGE), 1)?;
    if is_off_balance(cx.g, me) {
        // `Stun()`: `CreatureCmd.Stun(Creature, DizzyMove)`
        monster::stun_internal_with(cx.g, me, Some(BOWLBUG_ROCK_DIZZY_MOVE), None);
    }
    Ok(())
}

/// `DizzyMove`: both the `DIZZY_MOVE` state and the stun move.
pub fn dizzy_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_OFF_BALANCE] = 0;
    Ok(())
}
