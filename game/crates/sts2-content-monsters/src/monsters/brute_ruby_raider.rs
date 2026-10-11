// PORT-STATUS: stub
//! `BruteRubyRaider` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/BruteRubyRaider.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class BruteRubyRaider : MonsterModel
// {
//     private const string _roarMove = "ROAR_MOVE";
//     private const int _roarStrength = 3;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 31, 30);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 34, 33);
//     private int BeatDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BEAT_MOVE", BeatMove, new SingleAttackIntent(BeatDamage));
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("ROAR_MOVE", RoarMove, new BuffIntent()));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task BeatMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BeatDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task RoarMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "ROAR_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BruteRubyRaider;

impl Hooks<CreatureId> for BruteRubyRaider {}

impl MonsterBehavior for BruteRubyRaider {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
