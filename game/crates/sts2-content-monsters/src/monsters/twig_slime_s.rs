// PORT-STATUS: stub
//! `TwigSlimeS` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TwigSlimeS.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TwigSlimeS : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 8, 7);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 12, 11);
//     private int TackleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TACKLE_MOVE", TackleMove, new SingleAttackIntent(TackleDamage));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task TackleMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(TackleDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_slime_impact")
//             .Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TwigSlimeS;

impl Hooks<CreatureId> for TwigSlimeS {}

impl MonsterBehavior for TwigSlimeS {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
