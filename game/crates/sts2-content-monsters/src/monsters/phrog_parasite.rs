// PORT-STATUS: done
//! `PhrogParasite` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/PhrogParasite.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class PhrogParasite : MonsterModel
// {
//     private const int _lashRepeat = 4;
//     private const int _infestAmt = 3;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 66, 61);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 68, 64);
//     private int LashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Plant;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<InfestedPower>(new ThrowingPlayerChoiceContext(), Creature, 4m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("INFECT_MOVE", InfectMove, new StatusIntent(3));
//         MoveState moveState2 = new MoveState("LASH_MOVE", LashMove, new MultiAttackIntent(LashDamage, 4));
//         RandomBranchState randomBranchState = new RandomBranchState("RAND");
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task LashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(LashDamage).WithHitCount(4).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.55f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitVfxNode(NWormyImpactVfx.Create)
//             .Execute(null);
//     }
//     private async Task InfectMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.75f);
//         foreach (Creature target in targets)
//         {
//             NWormyImpactVfx nWormyImpactVfx = NWormyImpactVfx.Create(target);
//             if (nWormyImpactVfx != null)
//             {
//                 target.GetVfxContainer()?.AddChildSafely(nWormyImpactVfx);
//             }
//         }
//         await CardPileCmd.AddToCombatAndPreview<Infection>(targets, PileType.Discard, 3, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::multi_attack;

pub struct PhrogParasite;

const LASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);
/// `_lashRepeat`
const LASH_REPEAT: i32 = 4;
/// `_infestAmt`
const INFEST_AMT: i32 = 3;

impl Hooks<CreatureId> for PhrogParasite {}

impl MonsterBehavior for PhrogParasite {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let infect = b.mv("INFECT_MOVE", infect_move, vec![Intent::Status(INFEST_AMT.into())]);
            let lash = b.mv("LASH_MOVE", lash_move, vec![Intent::MultiAttack(LASH_DAMAGE.into(), LASH_REPEAT.into())]);
            // The C# also builds a "RAND" state (both moves, CannotRepeat) that nothing leads to.
            let rand = b.random("RAND");
            b.follow(infect, lash);
            b.follow(lash, infect);
            b.branch(rand, infect, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, lash, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(infect);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::InfestedPower, me, Dec::from_i32(4), Some(me), None)?;
        Ok(())
    }
}

fn lash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(LASH_DAMAGE), LASH_REPEAT)
}

fn infect_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Infection, PileType::Discard, INFEST_AMT)?;
    Ok(())
}
