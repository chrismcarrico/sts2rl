// PORT-STATUS: done
//! `Entomancer` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Entomancer.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Entomancer : MonsterModel
// {
//     private const string _rangedAttackMove = "attack_ranged";
//     private const string _attackRangedSfx = "event:/sfx/enemy/enemy_attacks/entomancer/entomancer_attack_ranged";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 155, 145);
//     public override int MaxInitialHp => MinInitialHp;
//     private int SpearMoveDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 20, 18);
//     private int BeesRepeat => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int BeesDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 3);
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/entomancer/entomancer_die";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<PersonalHivePower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("PHEROMONE_SPIT_MOVE", SpitMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("BEES_MOVE", BeesMove, new MultiAttackIntent(BeesDamage, BeesRepeat));
//         MoveState moveState3 = (MoveState)(moveState2.FollowUpState = new MoveState("SPEAR_MOVE", SpearMove, new SingleAttackIntent(SpearMoveDamage)));
//         moveState3.FollowUpState = moveState;
//         moveState.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task SpitMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         PersonalHivePower personalHivePower = Creature.Powers.OfType<PersonalHivePower>().First();
//         if (personalHivePower.Amount < 3)
//         {
//             await PowerCmd.Apply<PersonalHivePower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         }
//         else
//         {
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//         }
//     }
//     private async Task BeesMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BeesDamage).WithHitCount(BeesRepeat).FromMonster(this)
//             .WithAttackerAnim("attack_ranged", 0.3f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/entomancer/entomancer_attack_ranged")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SpearMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SpearMoveDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/entomancer/entomancer_attack_ranged")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState5 = new AnimState("attack_ranged");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState5.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("attack_ranged", animState5);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct Entomancer;

const SPEAR_MOVE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 20, 18);
const BEES_REPEAT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const BEES_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 3);

impl Hooks<CreatureId> for Entomancer {}

impl MonsterBehavior for Entomancer {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let spit = b.mv("PHEROMONE_SPIT_MOVE", spit_move, vec![Intent::Buff]);
            let bees = b.mv("BEES_MOVE", bees_move, vec![Intent::MultiAttack(BEES_DAMAGE.into(), BEES_REPEAT.into())]);
            let spear = b.mv("SPEAR_MOVE", spear_move, vec![Intent::SingleAttack(SPEAR_MOVE_DAMAGE.into())]);
            b.follow(bees, spear);
            b.follow(spear, spit);
            b.follow(spit, bees);
            b.initial(bees);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::PersonalHivePower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
}

fn spit_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    // `Creature.Powers.OfType<PersonalHivePower>().First()`
    let personal_hive = cx.get_power(me, PowerId::PersonalHivePower).expect("Sequence contains no elements");
    if cx.power(personal_hive).amount < 3 {
        PowerCmd::apply(cx, PowerId::PersonalHivePower, me, Dec::ONE, Some(me), None)?;
        PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::ONE, Some(me), None)?;
    } else {
        PowerCmd::apply(cx, PowerId::StrengthPower, me, dec!(2), Some(me), None)?;
    }
    Ok(())
}

fn bees_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(BEES_DAMAGE), cx.asc(BEES_REPEAT))
}

fn spear_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SPEAR_MOVE_DAMAGE), 1)
}
