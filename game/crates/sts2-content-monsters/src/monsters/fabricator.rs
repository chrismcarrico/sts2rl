// PORT-STATUS: stub
//! `Fabricator` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Fabricator.cs`
//
// Other overrides: HurtSfx, MinInitialHp, MaxInitialHp, ShouldFadeAfterDeath, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Fabricator : MonsterModel
// {
//     private const string _fabricateTrigger = "fabricate";
//     private const string _fabricatingStrikeMove = "FABRICATING_STRIKE_MOVE";
//     public static readonly HashSet<MonsterModel> aggroSpawns = new HashSet<MonsterModel>
//     {
//         ModelDb.Monster<Zapbot>(),
//         ModelDb.Monster<Stabbot>()
//     };
//     public static readonly HashSet<MonsterModel> defenseSpawns = new HashSet<MonsterModel>
//     {
//         ModelDb.Monster<Guardbot>(),
//         ModelDb.Monster<Noisebot>()
//     };
//     private MonsterModel? _lastSpawned;
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/fabricator/fabricator_hurt";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 155, 150);
//     public override int MaxInitialHp => MinInitialHp;
//     private int FabricatingStrikeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 21, 18);
//     private int DisintegrateDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 11);
//     public override bool ShouldFadeAfterDeath => false;
//     private bool CanFabricate => Creature.CombatState.GetTeammatesOf(Creature).Count((Creature c) => c.IsAlive) < 4;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("FABRICATE_MOVE", FabricateMove, new SummonIntent());
//         MoveState moveState2 = new MoveState("FABRICATING_STRIKE_MOVE", FabricatingStrikeMove, new SingleAttackIntent(FabricatingStrikeDamage), new SummonIntent());
//         MoveState moveState3 = new MoveState("DISINTEGRATE_MOVE", DisintegrateMove, new SingleAttackIntent(DisintegrateDamage));
//         RandomBranchState randomBranchState = new RandomBranchState("RAND");
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CanRepeatForever, () => 1f);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CanRepeatForever, () => 1f);
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("fabricateBranch");
//         conditionalBranchState.AddState(randomBranchState, () => CanFabricate);
//         conditionalBranchState.AddState(moveState3, () => !CanFabricate);
//         moveState.FollowUpState = conditionalBranchState;
//         moveState3.FollowUpState = conditionalBranchState;
//         moveState2.FollowUpState = conditionalBranchState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(conditionalBranchState);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, conditionalBranchState);
//     }
//     private async Task FabricateMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "fabricate", 0f);
//         await SpawnDefensiveBot();
//         await SpawnAggroBot();
//     }
//     private async Task FabricatingStrikeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(FabricatingStrikeDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await SpawnAggroBot();
//     }
//     private async Task DisintegrateMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(DisintegrateDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SpawnDefensiveBot()
//     {
//         await SpawnBot(defenseSpawns);
//     }
//     private async Task SpawnAggroBot()
//     {
//         await SpawnBot(aggroSpawns);
//     }
//     private async Task SpawnBot(IEnumerable<MonsterModel> options)
//     {
//         if (CombatState.IsLiveCombat())
//         {
//             List<MonsterModel> items = options.Where((MonsterModel m) => m != _lastSpawned).ToList();
//             Creature target = await CreatureCmd.Add((_lastSpawned = RunRng.MonsterAi.NextItem(items)).ToMutable(), CombatState, CombatSide.Enemy, CombatState.Encounter.GetNextSlot(CombatState));
//             await PowerCmd.Apply<MinionPower>(new ThrowingPlayerChoiceContext(), target, 1m, Creature, null);
//         }
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState5 = new AnimState("fabricate");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         animState.AddBranch("Hit", animState4);
//         animState2.AddBranch("Hit", animState4);
//         animState4.AddBranch("Hit", animState4);
//         creatureAnimator.AddAnyState("fabricate", animState5);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "FABRICATING_STRIKE_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Fabricator;

impl Hooks<CreatureId> for Fabricator {}

impl MonsterBehavior for Fabricator {
    fn ported(&self) -> bool {
        false
    }
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        sts2_core::monster::unported_graph()
    }
}
