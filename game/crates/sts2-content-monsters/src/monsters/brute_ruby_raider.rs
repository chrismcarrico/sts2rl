// PORT-STATUS: done
//! `BruteRubyRaider` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/BruteRubyRaider.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class BruteRubyRaider : MonsterModel
// {
//     private const string _roarMove = "ROAR_MOVE";
//     private const int _roarStrength = 3;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 31, 30);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 34, 33);
//     private int BeatDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BEAT_MOVE", BeatMove, new SingleAttackIntent(BeatDamage));
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("ROAR_MOVE", RoarMove, new BuffIntent()));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task BeatMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BeatDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task RoarMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "ROAR_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct BruteRubyRaider;

const BEAT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
/// `_roarStrength`
const ROAR_STRENGTH: i32 = 3;

impl Hooks<CreatureId> for BruteRubyRaider {}

impl MonsterBehavior for BruteRubyRaider {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let beat = b.mv("BEAT_MOVE", beat_move, vec![Intent::SingleAttack(BEAT_DAMAGE.into())]);
            let roar = b.mv("ROAR_MOVE", roar_move, vec![Intent::Buff]);
            b.follow(beat, roar);
            b.follow(roar, beat);
            b.initial(beat);
        })
    }
}

fn beat_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(BEAT_DAMAGE))
}

fn roar_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(ROAR_STRENGTH), Some(me), None)?;
    Ok(())
}
