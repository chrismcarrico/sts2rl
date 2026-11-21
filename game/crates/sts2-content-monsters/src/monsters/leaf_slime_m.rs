// PORT-STATUS: done
//! `LeafSlimeM` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/LeafSlimeM.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class LeafSlimeM : MonsterModel
// {
//     private const int _stickyAmount = 2;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 33, 32);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 36, 35);
//     private int ClumpDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CLUMP_SHOT", ClumpShotMove, new SingleAttackIntent(ClumpDamage));
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("STICKY_SHOT", StickyShotMove, new StatusIntent(2))
//         {
//             FollowUpState = moveState
//         });
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task ClumpShotMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ClumpDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_slime_impact")
//             .Execute(null);
//     }
//     private async Task StickyShotMove(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff)
//         {
//             Vector2? vector = null;
//             foreach (Creature target in targets)
//             {
//                 NCreature creatureNode = target.GetCreatureNode();
//                 if (creatureNode != null && (!vector.HasValue || vector.Value.X > creatureNode.GlobalPosition.X))
//                 {
//                     vector = creatureNode.VfxSpawnPosition;
//                 }
//             }
//             Node2D node2D = Creature.GetCreatureNode()?.GetSpecialNode<Node2D>("Visuals/SpitTarget");
//             if (node2D != null && vector.HasValue)
//             {
//                 node2D.GlobalPosition = vector.Value;
//             }
//         }
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 1f);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_slime_impact");
//         await CardPileCmd.AddToCombatAndPreview<Slimed>(targets, PileType.Discard, 2, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::attack;

pub struct LeafSlimeM;

const CLUMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
/// `_stickyAmount`
const STICKY_AMOUNT: i32 = 2;

impl Hooks<CreatureId> for LeafSlimeM {}

impl MonsterBehavior for LeafSlimeM {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let clump_shot = b.mv("CLUMP_SHOT", clump_shot_move, vec![Intent::SingleAttack(CLUMP_DAMAGE.into())]);
            let sticky_shot = b.mv("STICKY_SHOT", sticky_shot_move, vec![Intent::Status(STICKY_AMOUNT.into())]);
            b.follow(clump_shot, sticky_shot);
            b.follow(sticky_shot, clump_shot);
            b.initial(sticky_shot);
        })
    }
}

fn clump_shot_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(CLUMP_DAMAGE))
}

fn sticky_shot_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Slimed, PileType::Discard, STICKY_AMOUNT)?;
    Ok(())
}
