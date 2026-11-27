// PORT-STATUS: done
//! `Wriggler` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Wriggler.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Wriggler : MonsterModel
// {
//     private const string _nastyBiteMoveId = "NASTY_BITE_MOVE";
//     private const string _spawnedMoveId = "SPAWNED_MOVE";
//     private const string _initMoveId = "INIT_MOVE";
//     private const int _wriggleStrength = 2;
//     private bool _startStunned;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 18, 17);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 22, 21);
//     private int BiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Plant;
//     public bool StartStunned
//     {
//         get
//         {
//             return _startStunned;
//         }
//         set
//         {
//             AssertMutable();
//             _startStunned = value;
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("NASTY_BITE_MOVE", BiteMove, new SingleAttackIntent(BiteDamage));
//         MoveState moveState2 = new MoveState("WRIGGLE_MOVE", WriggleMove, new BuffIntent(), new StatusIntent(1));
//         MoveState moveState3 = new MoveState("SPAWNED_MOVE", SpawnedMove, new StunIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("INIT_MOVE");
//         conditionalBranchState.AddState(moveState, () => Creature.SlotName == "wriggler1");
//         conditionalBranchState.AddState(moveState2, () => Creature.SlotName == "wriggler2");
//         conditionalBranchState.AddState(moveState, () => Creature.SlotName == "wriggler3");
//         conditionalBranchState.AddState(moveState2, () => Creature.SlotName == "wriggler4");
//         moveState3.FollowUpState = conditionalBranchState;
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState3);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(conditionalBranchState);
//         MonsterState initialState = (StartStunned ? ((MonsterState)moveState3) : ((MonsterState)conditionalBranchState));
//         return new MonsterMoveStateMachine(list, initialState);
//     }
//     private Task SpawnedMove(IReadOnlyList<Creature> targets)
//     {
//         return Task.CompletedTask;
//     }
//     private async Task BiteMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BiteDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_bite")
//             .WithHitVfxNode(NWormyImpactVfx.Create)
//             .Execute(null);
//     }
//     private async Task WriggleMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(AttackSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Attack", 0.15f);
//         foreach (Creature target in targets)
//         {
//             NWormyImpactVfx nWormyImpactVfx = NWormyImpactVfx.Create(target);
//             if (nWormyImpactVfx != null)
//             {
//                 target.GetVfxContainer()?.AddChildSafely(nWormyImpactVfx);
//             }
//         }
//         await CardPileCmd.AddToCombatAndPreview<Infection>(targets, PileType.Discard, 1, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         if (moveStateId != "NASTY_BITE_MOVE")
//         {
//             return moveStateId != "SPAWNED_MOVE";
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::attack;

pub struct Wriggler;

/// `_startStunned` (set by the spawner: `InfestedPower` sets it, `DenseVegetationEventEncounter` clears it).
pub const START_STUNNED: usize = 0;

const BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
/// `_wriggleStrength`
const WRIGGLE_STRENGTH: i32 = 2;

impl Hooks<CreatureId> for Wriggler {}

fn in_slot_1(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("wriggler1")
}
fn in_slot_2(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("wriggler2")
}
fn in_slot_3(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("wriggler3")
}
fn in_slot_4(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("wriggler4")
}

fn build(b: &mut GraphBuilder, start_stunned: bool) {
    let bite = b.mv("NASTY_BITE_MOVE", bite_move, vec![Intent::SingleAttack(BITE_DAMAGE.into())]);
    let wriggle = b.mv("WRIGGLE_MOVE", wriggle_move, vec![Intent::Buff, Intent::Status(1.into())]);
    let spawned = b.mv("SPAWNED_MOVE", spawned_move, vec![Intent::Stun]);
    let init = b.conditional("INIT_MOVE");
    b.cond(init, bite, in_slot_1);
    b.cond(init, wriggle, in_slot_2);
    b.cond(init, bite, in_slot_3);
    b.cond(init, wriggle, in_slot_4);
    b.follow(spawned, init);
    b.follow(bite, wriggle);
    b.follow(wriggle, bite);
    b.initial(if start_stunned { spawned } else { init });
}

impl MonsterBehavior for Wriggler {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        if g.monster(me).state[START_STUNNED] != 0 {
            graph!(|b| { build(b, true) })
        } else {
            graph!(|b| { build(b, false) })
        }
    }
}

fn spawned_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}

fn bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(BITE_DAMAGE))
}

fn wriggle_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Infection, PileType::Discard, 1)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(WRIGGLE_STRENGTH), Some(me), None)?;
    Ok(())
}
