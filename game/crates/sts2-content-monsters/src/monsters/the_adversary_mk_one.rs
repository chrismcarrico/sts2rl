// PORT-STATUS: done
//! `TheAdversaryMkOne` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TheAdversaryMkOne.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TheAdversaryMkOne : MonsterModel
// {
//     public override int MinInitialHp => 100;
//     public override int MaxInitialHp => MinInitialHp;
//     private int SmashDamage => 12;
//     private int BeamDamage => 15;
//     private int BarrageDamage => 8;
//     private int BarrageRepeat => 2;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 0m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SMASH_MOVE", SmashMove, new SingleAttackIntent(SmashDamage));
//         MoveState moveState2 = new MoveState("BEAM_MOVE", BeamMove, new SingleAttackIntent(BeamDamage));
//         MoveState moveState3 = new MoveState("BARRAGE_MOVE", BarrageMove, new MultiAttackIntent(BarrageDamage, BarrageRepeat), new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task SmashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SmashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task BeamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BeamDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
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
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheAdversaryMkOne;

const SMASH_DAMAGE: i32 = 12;
const BEAM_DAMAGE: i32 = 15;
const BARRAGE_DAMAGE: i32 = 8;
const BARRAGE_REPEAT: i32 = 2;

impl Hooks<CreatureId> for TheAdversaryMkOne {}

impl MonsterBehavior for TheAdversaryMkOne {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let first = b.mv("SMASH_MOVE", smash_move, vec![Intent::SingleAttack(SMASH_DAMAGE.into())]);
            let second = b.mv("BEAM_MOVE", beam_move, vec![Intent::SingleAttack(BEAM_DAMAGE.into())]);
            let barrage = b.mv("BARRAGE_MOVE", barrage_move, vec![Intent::MultiAttack(BARRAGE_DAMAGE.into(), BARRAGE_REPEAT.into()), Intent::Buff]);
            b.follow(first, second);
            b.follow(second, barrage);
            b.follow(barrage, first);
            b.initial(first);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        // base.AfterAddedToRoom() is a no-op.
        // Amount 0: `PowerCmd.Apply` does nothing for a zero amount (kept literally).
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, Dec::from_i32(0), Some(me), None)?;
        Ok(())
    }
}

fn smash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(SMASH_DAMAGE)).from_monster(me).execute(cx)?;
    Ok(())
}

fn beam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(BEAM_DAMAGE)).from_monster(me).execute(cx)?;
    Ok(())
}

fn barrage_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(BARRAGE_DAMAGE)).with_hit_count(BARRAGE_REPEAT).from_monster(me).execute(cx)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}
