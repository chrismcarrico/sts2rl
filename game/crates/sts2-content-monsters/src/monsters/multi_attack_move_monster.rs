// PORT-STATUS: done
//! `MultiAttackMoveMonster` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/MultiAttackMoveMonster.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class MultiAttackMoveMonster : MonsterModel
// {
//     public const int repeat = 5;
//     public override LocString Title => MonsterModel.L10NMonsterLookup("BIG_DUMMY.name");
//     public override int MinInitialHp => 999;
//     public override int MaxInitialHp => 999;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("POKE", PokeMove, new MultiAttackIntent(1, 5));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task PokeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(1m).WithHitCount(5).FromMonster(this)
//             .Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MultiAttackMoveMonster;

/// `repeat`
pub const REPEAT: i32 = 5;

impl Hooks<CreatureId> for MultiAttackMoveMonster {}

impl MonsterBehavior for MultiAttackMoveMonster {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let poke = b.mv("POKE", poke_move, vec![Intent::MultiAttack(1.into(), REPEAT.into())]);
            b.follow(poke, poke);
            b.initial(poke);
        })
    }
}

fn poke_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::ONE).with_hit_count(REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}
