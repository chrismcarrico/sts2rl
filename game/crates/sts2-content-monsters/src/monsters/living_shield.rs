// PORT-STATUS: done
//! `LivingShield` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/LivingShield.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, HasDeathSfx, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class LivingShield : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 65, 55);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override bool HasDeathSfx => false;
//     private int ShieldSlamDamage => 6;
//     private int SmashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 18, 16);
//     private int EnrageStr => 3;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<RampartPower>(new ThrowingPlayerChoiceContext(), Creature, 25m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SHIELD_SLAM_MOVE", ShieldSlamMove, new SingleAttackIntent(ShieldSlamDamage));
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("SHIELD_SLAM_BRANCH");
//         MoveState moveState2 = new MoveState("SMASH_MOVE", SmashMove, new SingleAttackIntent(SmashDamage), new BuffIntent());
//         moveState.FollowUpState = conditionalBranchState;
//         conditionalBranchState.AddState(moveState, () => GetAllyCount() > 0);
//         conditionalBranchState.AddState(moveState2, () => GetAllyCount() == 0);
//         moveState2.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(conditionalBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ShieldSlamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ShieldSlamDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SmashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SmashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, EnrageStr, Creature, null);
//     }
//     private int GetAllyCount()
//     {
//         return Creature.CombatState.GetTeammatesOf(Creature).Count((Creature c) => c.IsAlive && c != Creature);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::attack;

pub struct LivingShield;

const SHIELD_SLAM_DAMAGE: i32 = 6;
const SMASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 18, 16);
const ENRAGE_STR: i32 = 3;

impl Hooks<CreatureId> for LivingShield {}

/// `GetAllyCount()`
fn get_ally_count(g: &Game, me: CreatureId) -> usize {
    // MP-OK: `GetTeammatesOf(Creature)` is the enemy side (the monster's teammates), not players.
    g.teammates_of(me).iter().filter(|c| g.is_alive(**c) && **c != me).count()
}
fn has_allies(g: &Game, me: CreatureId) -> bool {
    get_ally_count(g, me) > 0
}
fn has_no_allies(g: &Game, me: CreatureId) -> bool {
    get_ally_count(g, me) == 0
}

impl MonsterBehavior for LivingShield {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let shield_slam = b.mv("SHIELD_SLAM_MOVE", shield_slam_move, vec![Intent::SingleAttack(SHIELD_SLAM_DAMAGE.into())]);
            let branch = b.conditional("SHIELD_SLAM_BRANCH");
            let smash = b.mv("SMASH_MOVE", smash_move, vec![Intent::SingleAttack(SMASH_DAMAGE.into()), Intent::Buff]);
            b.follow(shield_slam, branch);
            b.cond(branch, shield_slam, has_allies);
            b.cond(branch, smash, has_no_allies);
            b.follow(smash, smash);
            b.initial(shield_slam);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::RampartPower, me, Dec::from_i32(25), Some(me), None)?;
        Ok(())
    }
}

fn shield_slam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, SHIELD_SLAM_DAMAGE)
}

fn smash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SMASH_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(ENRAGE_STR), Some(me), None)?;
    Ok(())
}
