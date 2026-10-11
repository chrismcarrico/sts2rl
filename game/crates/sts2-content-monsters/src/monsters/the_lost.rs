// PORT-STATUS: done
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

use crate::helpers_monsters_glory::multi_attack;

pub struct TheLost;

const EYE_LASERS_REPEAT: i32 = 2;
const EYE_LASERS_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);
const DEBILITATING_SMOG_STRENGTH_STEAL_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 2, 2);

impl Hooks<CreatureId> for TheLost {}

impl MonsterBehavior for TheLost {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let smog = b.mv("DEBILITATING_SMOG", debilitating_smog_move, vec![Intent::Debuff, Intent::Buff]);
            let eye_lasers = b.mv("EYE_LASERS", eye_lasers_move, vec![Intent::MultiAttack(EYE_LASERS_DAMAGE.into(), EYE_LASERS_REPEAT.into())]);
            b.follow(smog, eye_lasers);
            b.follow(eye_lasers, smog);
            b.initial(smog);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::PossessStrengthPower, me, Dec::ONE, None, None)?;
        Ok(())
    }
}

fn debilitating_smog_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    let amount = cx.asc(DEBILITATING_SMOG_STRENGTH_STEAL_AMOUNT);
    PowerCmd::apply_all(cx, PowerId::StrengthPower, targets, Dec::from_i32(-amount), Some(me), None)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(amount), Some(me), None)?;
    Ok(())
}

fn eye_lasers_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(EYE_LASERS_DAMAGE), EYE_LASERS_REPEAT)
}
