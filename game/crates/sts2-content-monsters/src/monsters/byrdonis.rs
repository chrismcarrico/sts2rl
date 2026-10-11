// PORT-STATUS: done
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

use crate::helpers_monsters_overgrowth::{attack, multi_attack};

pub struct Byrdonis;

const PECK_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const PECK_REPEAT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 3);
const SWOOP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 17);

impl Hooks<CreatureId> for Byrdonis {}

impl MonsterBehavior for Byrdonis {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let peck = b.mv("PECK_MOVE", peck_move, vec![Intent::MultiAttack(PECK_DAMAGE.into(), PECK_REPEAT.into())]);
            let swoop = b.mv("SWOOP_MOVE", swoop_move, vec![Intent::SingleAttack(SWOOP_DAMAGE.into())]);
            b.follow(peck, swoop);
            b.follow(swoop, peck);
            b.initial(swoop);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::TerritorialPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
}

fn peck_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PECK_DAMAGE), cx.asc(PECK_REPEAT))
}

fn swoop_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SWOOP_DAMAGE))
}
