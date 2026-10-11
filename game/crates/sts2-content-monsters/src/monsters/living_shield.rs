// PORT-STATUS: stub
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

pub struct LivingShield;

impl Hooks<CreatureId> for LivingShield {}

impl MonsterBehavior for LivingShield {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
