// PORT-STATUS: stub
//! `Byrdonis` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Byrdonis.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, TakeDamageSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Byrdonis : MonsterModel
// {
//     private const string _angryTrigger = "Angry";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 90, 81);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 90, 84);
//     private static int PeckDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private static int PeckRepeat => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 3);
//     private static int SwoopDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 17);
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/byrdonis/byrdonis_die";
//     public override string TakeDamageSfx => "event:/sfx/enemy/enemy_attacks/byrdonis/byrdonis_hurt";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<TerritorialPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("PECK_MOVE", PeckMove, new MultiAttackIntent(PeckDamage, PeckRepeat));
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("SWOOP_MOVE", SwoopMove, new SingleAttackIntent(SwoopDamage))
//         {
//             FollowUpState = moveState
//         });
//         list.Add(moveState2);
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task PeckMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PeckDamage).WithHitCount(PeckRepeat).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.4f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SwoopMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SwoopDamage).FromMonster(this).WithAttackerAnim("Attack", 0.4f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hurt");
//         AnimState animState3 = new AnimState("attack");
//         AnimState state = new AnimState("die");
//         AnimState animState4 = new AnimState("get_angry");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Angry", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Byrdonis;

impl Hooks<CreatureId> for Byrdonis {}

impl MonsterBehavior for Byrdonis {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
