// PORT-STATUS: done
//! `LeafSlimeS` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/LeafSlimeS.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class LeafSlimeS : MonsterModel
// {
//     private const int _goopAmount = 1;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 12, 11);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 16, 15);
//     private int TackleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TACKLE_MOVE", TackleMove, new SingleAttackIntent(TackleDamage));
//         MoveState moveState2 = new MoveState("GOOP_MOVE", GoopMove, new StatusIntent(1));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND")));
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, randomBranchState);
//     }
//     private async Task TackleMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(TackleDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_slime_impact")
//             .Execute(null);
//     }
//     private async Task GoopMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         SfxCmd.Play(AttackSfx);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_slime_impact");
//         await CardPileCmd.AddToCombatAndPreview<Slimed>(targets, PileType.Discard, 1, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::attack;

pub struct LeafSlimeS;

const TACKLE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
/// `_goopAmount`
const GOOP_AMOUNT: i32 = 1;

impl Hooks<CreatureId> for LeafSlimeS {}

impl MonsterBehavior for LeafSlimeS {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let tackle = b.mv("TACKLE_MOVE", tackle_move, vec![Intent::SingleAttack(TACKLE_DAMAGE.into())]);
            let goop = b.mv("GOOP_MOVE", goop_move, vec![Intent::Status(GOOP_AMOUNT.into())]);
            let rand = b.random("RAND");
            b.follow(tackle, rand);
            b.follow(goop, rand);
            b.branch(rand, tackle, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, goop, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(rand);
        })
    }
}

fn tackle_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(TACKLE_DAMAGE))
}

fn goop_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Slimed, PileType::Discard, GOOP_AMOUNT)?;
    Ok(())
}
