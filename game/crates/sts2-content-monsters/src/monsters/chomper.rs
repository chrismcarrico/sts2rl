// PORT-STATUS: done
//! `Chomper` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Chomper.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfx, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Chomper : MonsterModel
// {
//     public const string screechMoveId = "SCREECH_MOVE";
//     private const int _screechStatusCount = 3;
//     private const int _clampRepeat = 2;
//     private bool _screamFirst;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 63, 60);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 67, 64);
//     private static int ClampDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     public bool ScreamFirst
//     {
//         get
//         {
//             return _screamFirst;
//         }
//         set
//         {
//             AssertMutable();
//             _screamFirst = value;
//         }
//     }
//     public override string TakeDamageSfx => "event:/sfx/enemy/enemy_attacks/chomper/chomper_hurt";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CLAMP_MOVE", ClampMove, new MultiAttackIntent(ClampDamage, 2));
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("SCREECH_MOVE", ScreechMove, new StatusIntent(3)));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         MoveState initialState = (_screamFirst ? moveState2 : moveState);
//         return new MonsterMoveStateMachine(list, initialState);
//     }
//     private async Task ClampMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ClampDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task ScreechMove(IReadOnlyList<Creature> targets)
//     {
//         LocString line = MonsterModel.L10NMonsterLookup("CHOMPER.moves.SCREECH.title");
//         TalkCmd.Play(line, Creature, VfxColor.Cyan);
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 1f);
//         await CardPileCmd.AddToCombatAndPreview<Dazed>(targets, PileType.Discard, 3, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::multi_attack;

pub struct Chomper;

/// `_screamFirst` (set by the encounter).
pub const SCREAM_FIRST: usize = 0;

const SCREECH_STATUS_COUNT: i32 = 3;
const CLAMP_REPEAT: i32 = 2;
const CLAMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);

impl Hooks<CreatureId> for Chomper {}

fn build(b: &mut GraphBuilder, scream_first: bool) {
    let clamp = b.mv("CLAMP_MOVE", clamp_move, vec![Intent::MultiAttack(CLAMP_DAMAGE.into(), CLAMP_REPEAT.into())]);
    let screech = b.mv("SCREECH_MOVE", screech_move, vec![Intent::Status(SCREECH_STATUS_COUNT.into())]);
    b.follow(clamp, screech);
    b.follow(screech, clamp);
    b.initial(if scream_first { screech } else { clamp });
}

impl MonsterBehavior for Chomper {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        if g.monster(me).state[SCREAM_FIRST] != 0 {
            graph!(|b| { build(b, true) })
        } else {
            graph!(|b| { build(b, false) })
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, dec!(2), Some(me), None)?;
        Ok(())
    }
}

fn clamp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(CLAMP_DAMAGE), CLAMP_REPEAT)
}

fn screech_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Dazed, PileType::Discard, SCREECH_STATUS_COUNT)?;
    Ok(())
}
