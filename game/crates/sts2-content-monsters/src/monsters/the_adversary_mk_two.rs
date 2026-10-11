// PORT-STATUS: done
//! `TheAdversaryMkTwo` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TheAdversaryMkTwo.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TheAdversaryMkTwo : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 200, 200);
//     public override int MaxInitialHp => MinInitialHp;
//     private int BashDamage => 13;
//     private int FlameBeamDamage => 16;
//     private int FlameBeamStatusCount => 1;
//     private int BarrageDamage => 9;
//     private int BarrageRepeat => 2;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BASH_MOVE", BashMove, new SingleAttackIntent(BashDamage));
//         MoveState moveState2 = new MoveState("FLAME_BEAM_MOVE", FlameBeamMove, new SingleAttackIntent(FlameBeamDamage));
//         MoveState moveState3 = new MoveState("BARRAGE_MOVE", BarrageMove, new MultiAttackIntent(BarrageDamage, BarrageRepeat), new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task BashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task FlameBeamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(FlameBeamDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task BarrageMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BarrageDamage).WithHitCount(BarrageRepeat).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheAdversaryMkTwo;

const BASH_DAMAGE: i32 = 13;
const FLAME_BEAM_DAMAGE: i32 = 16;
const BARRAGE_DAMAGE: i32 = 9;
const BARRAGE_REPEAT: i32 = 2;
// DROPPED: `FlameBeamStatusCount` (declared, never read).

impl Hooks<CreatureId> for TheAdversaryMkTwo {}

impl MonsterBehavior for TheAdversaryMkTwo {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let first = b.mv("BASH_MOVE", bash_move, vec![Intent::SingleAttack(BASH_DAMAGE.into())]);
            let second = b.mv("FLAME_BEAM_MOVE", flame_beam_move, vec![Intent::SingleAttack(FLAME_BEAM_DAMAGE.into())]);
            let barrage = b.mv("BARRAGE_MOVE", barrage_move, vec![Intent::MultiAttack(BARRAGE_DAMAGE.into(), BARRAGE_REPEAT.into()), Intent::Buff]);
            b.follow(first, second);
            b.follow(second, barrage);
            b.follow(barrage, first);
            b.initial(first);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        // base.AfterAddedToRoom() is a no-op.
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, Dec::from_i32(1), Some(me), None)?;
        Ok(())
    }
}

fn bash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(BASH_DAMAGE)).from_monster(me).execute(cx)?;
    Ok(())
}

fn flame_beam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(FLAME_BEAM_DAMAGE)).from_monster(me).execute(cx)?;
    Ok(())
}

fn barrage_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(BARRAGE_DAMAGE)).with_hit_count(BARRAGE_REPEAT).from_monster(me).execute(cx)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(3), Some(me), None)?;
    Ok(())
}
