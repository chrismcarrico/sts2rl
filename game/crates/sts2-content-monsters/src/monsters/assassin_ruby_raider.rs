// PORT-STATUS: done
//! `AssassinRubyRaider` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/AssassinRubyRaider.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class AssassinRubyRaider : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 24, 23);
//     private static int KillshotDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("KILLSHOT_MOVE", KillshotMove, new SingleAttackIntent(KillshotDamage));
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task KillshotMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(KillshotDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct AssassinRubyRaider;

const KILLSHOT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);

impl Hooks<CreatureId> for AssassinRubyRaider {}

impl MonsterBehavior for AssassinRubyRaider {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let killshot = b.mv("KILLSHOT_MOVE", killshot_move, vec![Intent::SingleAttack(KILLSHOT_DAMAGE.into())]);
            b.follow(killshot, killshot);
            b.initial(killshot);
        })
    }
}

fn killshot_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(KILLSHOT_DAMAGE))
}
