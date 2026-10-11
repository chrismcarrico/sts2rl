// PORT-STATUS: stub
//! `TheLost` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TheLost.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TheLost : MonsterModel
// {
//     private const int _eyeLasersRepeat = 2;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 99, 93);
//     public override int MaxInitialHp => MinInitialHp;
//     private int EyeLasersDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     private int DebilitatingSmogStrengthStealAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 2, 2);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override async Task AfterAddedToRoom()
//     {
//         await PowerCmd.Apply<PossessStrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, null, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("DEBILITATING_SMOG", DebilitatingSmogMove, new DebuffIntent(), new BuffIntent());
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("EYE_LASERS", EyeLasersMove, new MultiAttackIntent(EyeLasersDamage, 2)));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task DebilitatingSmogMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), targets, -DebilitatingSmogStrengthStealAmount, Creature, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, DebilitatingSmogStrengthStealAmount, Creature, null);
//     }
//     private async Task EyeLasersMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(EyeLasersDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheLost;

impl Hooks<CreatureId> for TheLost {}

impl MonsterBehavior for TheLost {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
