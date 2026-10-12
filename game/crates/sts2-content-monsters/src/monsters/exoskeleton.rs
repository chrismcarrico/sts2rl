// PORT-STATUS: done
//! `Exoskeleton` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Exoskeleton.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, AttackSfx, DeathSfx, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Exoskeleton : MonsterModel
// {
//     private const string _buffTrigger = "Buff";
//     private const int _buffAmount = 2;
//     private const string _heavyAttackTrigger = "HeavyAttack";
//     private const string _attackHeavySfx = "event:/sfx/enemy/enemy_attacks/roaches/roaches_attack_heavy";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/roaches/roaches_buff";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 25, 24);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 29, 28);
//     private int SkitterDamage => 1;
//     private int SkitterRepeats => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int MandiblesDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/roaches/roaches_attack";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/roaches/roaches_die";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Insect;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<HardToKillPower>(new ThrowingPlayerChoiceContext(), Creature, 9m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SKITTER_MOVE", SkitterMove, new MultiAttackIntent(SkitterDamage, SkitterRepeats));
//         MoveState moveState2 = new MoveState("MANDIBLES_MOVE", MandiblesMove, new SingleAttackIntent(MandiblesDamage));
//         MoveState moveState3 = new MoveState("ENRAGE_MOVE", EnrageMove, new BuffIntent());
//         RandomBranchState randomBranchState = new RandomBranchState("RAND");
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat, 1f);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat, 1f);
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("INIT_MOVE");
//         conditionalBranchState.AddState(moveState, () => Creature.SlotName == "first");
//         conditionalBranchState.AddState(moveState2, () => Creature.SlotName == "second");
//         conditionalBranchState.AddState(moveState3, () => Creature.SlotName == "third");
//         conditionalBranchState.AddState(randomBranchState, () => Creature.SlotName == "fourth");
//         moveState.FollowUpState = randomBranchState;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = randomBranchState;
//         list.Add(conditionalBranchState);
//         list.Add(randomBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, conditionalBranchState);
//     }
//     private async Task SkitterMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SkitterDamage).WithHitCount(SkitterRepeats).FromMonster(this)
//             .OnlyPlayAnimOnce()
//             .WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task MandiblesMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(MandiblesDamage).FromMonster(this).WithAttackerAnim("HeavyAttack", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/roaches/roaches_attack_heavy")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task EnrageMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/roaches/roaches_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Buff", 0.3f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState state = new AnimState("die");
//         AnimState animState2 = new AnimState("hurt");
//         AnimState animState3 = new AnimState("cast");
//         AnimState animState4 = new AnimState("buff");
//         AnimState animState5 = new AnimState("attack");
//         AnimState animState6 = new AnimState("attack_heavy");
//         animState5.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState2.NextState = animState;
//         animState6.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Hit", animState2);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Attack", animState5);
//         creatureAnimator.AddAnyState("HeavyAttack", animState6);
//         creatureAnimator.AddAnyState("Buff", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct Exoskeleton;

const BUFF_AMOUNT: i32 = 2;
const SKITTER_DAMAGE: i32 = 1;
const SKITTER_REPEATS: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const MANDIBLES_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);

impl Hooks<CreatureId> for Exoskeleton {}

fn in_first(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("first")
}
fn in_second(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("second")
}
fn in_third(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("third")
}
fn in_fourth(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("fourth")
}

impl MonsterBehavior for Exoskeleton {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let skitter = b.mv("SKITTER_MOVE", skitter_move, vec![Intent::MultiAttack(SKITTER_DAMAGE.into(), SKITTER_REPEATS.into())]);
            let mandibles = b.mv("MANDIBLES_MOVE", mandibles_move, vec![Intent::SingleAttack(MANDIBLES_DAMAGE.into())]);
            let enrage = b.mv("ENRAGE_MOVE", enrage_move, vec![Intent::Buff]);
            let rand = b.random("RAND");
            b.branch(rand, skitter, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, mandibles, MoveRepeatType::CannotRepeat, 1.0);
            let init = b.conditional("INIT_MOVE");
            b.cond(init, skitter, in_first);
            b.cond(init, mandibles, in_second);
            b.cond(init, enrage, in_third);
            b.cond(init, rand, in_fourth);
            b.follow(skitter, rand);
            b.follow(mandibles, enrage);
            b.follow(enrage, rand);
            b.initial(init);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::HardToKillPower, me, dec!(9), Some(me), None)?;
        Ok(())
    }
}

fn skitter_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, SKITTER_DAMAGE, cx.asc(SKITTER_REPEATS))
}

fn mandibles_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(MANDIBLES_DAMAGE), 1)
}

fn enrage_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(BUFF_AMOUNT), Some(me), None)?;
    Ok(())
}
