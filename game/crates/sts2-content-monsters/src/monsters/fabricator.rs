// PORT-STATUS: done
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

use sts2_core::monster::attack;

pub struct Fabricator;

/// `_lastSpawned`: 0 for null, otherwise the `MonsterId` as an integer plus one.
const LAST_SPAWNED: usize = 0;

/// `aggroSpawns` (a `HashSet` that is only ever enumerated in insertion order).
pub const AGGRO_SPAWNS: [MonsterId; 2] = [MonsterId::Zapbot, MonsterId::Stabbot];
/// `defenseSpawns`
pub const DEFENSE_SPAWNS: [MonsterId; 2] = [MonsterId::Guardbot, MonsterId::Noisebot];

const FABRICATING_STRIKE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 21, 18);
const DISINTEGRATE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 11);

impl Hooks<CreatureId> for Fabricator {}

/// `CanFabricate`
fn can_fabricate(g: &Game, me: CreatureId) -> bool {
    // MP-OK: `GetTeammatesOf(Creature)` is the enemy side (the monster's teammates), not players.
    g.teammates_of(me).iter().filter(|c| g.is_alive(**c)).count() < 4
}
fn cannot_fabricate(g: &Game, me: CreatureId) -> bool {
    !can_fabricate(g, me)
}

impl MonsterBehavior for Fabricator {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let fabricate = b.mv("FABRICATE_MOVE", fabricate_move, vec![Intent::Summon]);
            let strike = b.mv("FABRICATING_STRIKE_MOVE", fabricating_strike_move, vec![Intent::SingleAttack(FABRICATING_STRIKE_DAMAGE.into()), Intent::Summon]);
            let disintegrate = b.mv("DISINTEGRATE_MOVE", disintegrate_move, vec![Intent::SingleAttack(DISINTEGRATE_DAMAGE.into())]);
            let rand = b.random("RAND");
            // AddBranch(state, MoveRepeatType.CanRepeatForever, () => 1f)
            b.branch(rand, fabricate, MoveRepeatType::CanRepeatForever, 1.0);
            b.branch(rand, strike, MoveRepeatType::CanRepeatForever, 1.0);
            let branch = b.conditional("fabricateBranch");
            b.cond(branch, rand, can_fabricate);
            b.cond(branch, disintegrate, cannot_fabricate);
            b.follow(fabricate, branch);
            b.follow(disintegrate, branch);
            b.follow(strike, branch);
            b.initial(branch);
        })
    }
}

fn fabricate_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    // SpawnDefensiveBot(), SpawnAggroBot()
    spawn_bot(cx, me, &DEFENSE_SPAWNS)?;
    spawn_bot(cx, me, &AGGRO_SPAWNS)?;
    Ok(())
}

fn fabricating_strike_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(FABRICATING_STRIKE_DAMAGE))?;
    spawn_bot(cx, me, &AGGRO_SPAWNS)?;
    Ok(())
}

fn disintegrate_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(DISINTEGRATE_DAMAGE))
}

/// `SpawnBot(options)`
fn spawn_bot(cx: &mut Cx, me: CreatureId, options: &[MonsterId]) -> R {
    let last_spawned = cx.monster(me).state[LAST_SPAWNED];
    let items: Vec<MonsterId> = options.iter().copied().filter(|m| *m as i32 + 1 != last_spawned).collect();
    let pick = cx.rng(Stream::MonsterAi).next_item(&items).expect("a bot to spawn");
    cx.monster_mut(me).state[LAST_SPAWNED] = pick as i32 + 1;
    // CombatState.Encounter.GetNextSlot(CombatState)
    let slot = combat::next_free_slot(cx.g);
    let target = CreatureCmd::add(cx, pick, Some(slot))?;
    PowerCmd::apply(cx, PowerId::MinionPower, target, Dec::ONE, Some(me), None)?;
    Ok(())
}
