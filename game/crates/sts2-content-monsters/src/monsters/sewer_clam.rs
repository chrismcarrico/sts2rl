// PORT-STATUS: done
//! `SewerClam` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SewerClam.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SewerClam : MonsterModel
// {
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/sewer_clam/sewer_clam_buff";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 58, 56);
//     public override int MaxInitialHp => MinInitialHp;
//     private int JetDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         int valueIfAscension = AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 9, 8);
//         await PowerCmd.Apply<PlatingPower>(new ThrowingPlayerChoiceContext(), Creature, valueIfAscension, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("PRESSURIZE_MOVE", PressurizeMove, new BuffIntent());
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("JET_MOVE", JetMove, new SingleAttackIntent(JetDamage)));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task PressurizeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/sewer_clam/sewer_clam_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 1f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 4m, Creature, null);
//     }
//     private async Task JetMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(JetDamage).FromMonster(this).WithAttackerAnim("Attack", 0.45f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SewerClam;

const JET_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);
const PLATING_AMOUNT: AscValue = AscValue::new(Ascension::ToughEnemies, 9, 8);

impl Hooks<CreatureId> for SewerClam {}

impl MonsterBehavior for SewerClam {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let pressurize = b.mv("PRESSURIZE_MOVE", pressurize_move, vec![Intent::Buff]);
            let jet = b.mv("JET_MOVE", jet_move, vec![Intent::SingleAttack(JET_DAMAGE.into())]);
            b.follow(pressurize, jet);
            b.follow(jet, pressurize);
            b.initial(jet);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        let value_if_ascension = cx.asc(PLATING_AMOUNT);
        PowerCmd::apply(cx, PowerId::PlatingPower, me, Dec::from_i32(value_if_ascension), Some(me), None)?;
        Ok(())
    }
}

fn pressurize_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, dec!(4), Some(me), None)?;
    Ok(())
}

fn jet_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(JET_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}
