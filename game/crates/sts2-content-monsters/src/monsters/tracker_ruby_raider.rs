// PORT-STATUS: stub
//! `TrackerRubyRaider` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TrackerRubyRaider.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TrackerRubyRaider : MonsterModel
// {
//     private const string _trackMove = "TRACK_MOVE";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 22, 21);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 26, 25);
//     private int HoundsDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 1, 1);
//     private int HoundsRepeat => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TRACK_MOVE", TrackMove, new DebuffIntent());
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("HOUNDS_MOVE", HoundsMove, new MultiAttackIntent(HoundsDamage, HoundsRepeat)));
//         moveState2.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task TrackMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Attack", 0.8f);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_attack_slash");
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     private async Task HoundsMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HoundsDamage).WithHitCount(HoundsRepeat).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.5f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "TRACK_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TrackerRubyRaider;

impl Hooks<CreatureId> for TrackerRubyRaider {}

impl MonsterBehavior for TrackerRubyRaider {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
