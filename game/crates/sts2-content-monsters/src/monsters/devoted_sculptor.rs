// PORT-STATUS: done
//! `DevotedSculptor` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/DevotedSculptor.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class DevotedSculptor : MonsterModel
// {
//     private static readonly LocString _forbiddenIncantationDialogue = new LocString("monsters", "DEVOTED_SCULPTOR.moves.FORBIDDEN_INCANTATION.banter");
//     private readonly int _ritualGain = 9;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 172, 162);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Fur;
//     private int SavageDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 12);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("FORBIDDEN_INCANTATION_MOVE", ForbiddenIncantationMove, new BuffIntent());
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("SAVAGE_MOVE", SavageMove, new SingleAttackIntent(SavageDamage)));
//         moveState2.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ForbiddenIncantationMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0f);
//         await Cmd.Wait(0.3f);
//         VfxCmd.PlayOnCreatureCenter(Creature, "vfx/vfx_scream");
//         TalkCmd.Play(_forbiddenIncantationDialogue, Creature, VfxColor.Blue);
//         await Cmd.CustomScaledWait(0.75f, 1f);
//         await PowerCmd.Apply<RitualPower>(new ThrowingPlayerChoiceContext(), Creature, _ritualGain, null, null);
//     }
//     private async Task SavageMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SavageDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::attack;

pub struct DevotedSculptor;

/// `_ritualGain`
const RITUAL_GAIN: i32 = 9;
const SAVAGE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 12);

impl Hooks<CreatureId> for DevotedSculptor {}

impl MonsterBehavior for DevotedSculptor {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let incantation = b.mv("FORBIDDEN_INCANTATION_MOVE", forbidden_incantation_move, vec![Intent::Buff]);
            let savage = b.mv("SAVAGE_MOVE", savage_move, vec![Intent::SingleAttack(SAVAGE_DAMAGE.into())]);
            b.follow(incantation, savage);
            b.follow(savage, savage);
            b.initial(incantation);
        })
    }
}

fn forbidden_incantation_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::RitualPower, me, Dec::from_i32(RITUAL_GAIN), None, None)?;
    Ok(())
}

fn savage_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SAVAGE_DAMAGE))
}
