// PORT-STATUS: stub
//! `ShrinkerBeetle` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/ShrinkerBeetle.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class ShrinkerBeetle : MonsterModel
// {
//     private const string _stompMove = "STOMP_MOVE";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 40, 38);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 42, 40);
//     private int ChompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int StompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 13);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Insect;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SHRINKER_MOVE", ShrinkMove, new DebuffIntent(strong: true));
//         MoveState moveState2 = new MoveState("CHOMP_MOVE", ChompMove, new SingleAttackIntent(ChompDamage));
//         MoveState moveState3 = new MoveState("STOMP_MOVE", StompMove, new SingleAttackIntent(StompDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ShrinkMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         NCombatRoom.Instance?.RadialBlur(VfxPosition.Left);
//         await PowerCmd.Apply<ShrinkPower>(new ThrowingPlayerChoiceContext(), targets, -1m, Creature, null);
//     }
//     private async Task ChompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ChompDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task StompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StompDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "STOMP_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShrinkerBeetle;

impl Hooks<CreatureId> for ShrinkerBeetle {}

impl MonsterBehavior for ShrinkerBeetle {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
