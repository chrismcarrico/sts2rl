// PORT-STATUS: done
//! `AxeRubyRaider` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/AxeRubyRaider.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class AxeRubyRaider : MonsterModel
// {
//     private const string _swing1Move = "SWING_1";
//     private const string _swing2Move = "SWING_2";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 21, 20);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 23, 22);
//     private int SwingDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     private int SwingBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     private int BigSwingDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 12);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SWING_1", SwingMove, new SingleAttackIntent(SwingDamage), new DefendIntent());
//         MoveState moveState2 = new MoveState("SWING_2", SwingMove, new SingleAttackIntent(SwingDamage), new DefendIntent());
//         MoveState moveState3 = new MoveState("BIG_SWING", BigSwingMove, new SingleAttackIntent(BigSwingDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task SwingMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SwingDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, SwingBlock, ValueProp.Move, null);
//     }
//     private async Task BigSwingMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BigSwingDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         if (moveStateId != "SWING_1")
//         {
//             return moveStateId != "SWING_2";
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct AxeRubyRaider;

const SWING_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
const SWING_BLOCK: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
const BIG_SWING_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 12);

impl Hooks<CreatureId> for AxeRubyRaider {}

impl MonsterBehavior for AxeRubyRaider {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let swing1 = b.mv("SWING_1", swing_move, vec![Intent::SingleAttack(SWING_DAMAGE.into()), Intent::Defend]);
            let swing2 = b.mv("SWING_2", swing_move, vec![Intent::SingleAttack(SWING_DAMAGE.into()), Intent::Defend]);
            let big_swing = b.mv("BIG_SWING", big_swing_move, vec![Intent::SingleAttack(BIG_SWING_DAMAGE.into())]);
            b.follow(swing1, swing2);
            b.follow(swing2, big_swing);
            b.follow(big_swing, swing1);
            b.initial(swing1);
        })
    }
}

fn swing_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SWING_DAMAGE))?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(SWING_BLOCK)), ValueProp::MOVE, None)?;
    Ok(())
}

fn big_swing_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(BIG_SWING_DAMAGE))
}
