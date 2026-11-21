// PORT-STATUS: done
//! `TwigSlimeM` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TwigSlimeM.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, HasPhobiaSpineSkin, TakeDamageSfxType, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TwigSlimeM : MonsterModel
// {
//     private const int _stickyAmount = 1;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 27, 26);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 29, 28);
//     protected override bool HasPhobiaSpineSkin => true;
//     private int ClumpDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 12, 11);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("POKEY_POUNCE_MOVE", ClumpShotMove, new SingleAttackIntent(ClumpDamage));
//         MoveState moveState2 = new MoveState("STICKY_SHOT_MOVE", StickyShotMove, new StatusIntent(1));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND")));
//         randomBranchState.AddBranch(moveState, 2);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(randomBranchState);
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
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.75f);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_slime_impact");
//         await CardPileCmd.AddToCombatAndPreview<Slimed>(targets, PileType.Discard, 1, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::attack;

pub struct TwigSlimeM;

const CLUMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 12, 11);
/// `_stickyAmount`
const STICKY_AMOUNT: i32 = 1;

impl Hooks<CreatureId> for TwigSlimeM {}

impl MonsterBehavior for TwigSlimeM {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let pokey_pounce = b.mv("POKEY_POUNCE_MOVE", clump_shot_move, vec![Intent::SingleAttack(CLUMP_DAMAGE.into())]);
            let sticky_shot = b.mv("STICKY_SHOT_MOVE", sticky_shot_move, vec![Intent::Status(STICKY_AMOUNT.into())]);
            let rand = b.random("RAND");
            b.follow(pokey_pounce, rand);
            b.follow(sticky_shot, rand);
            // AddBranch(state, maxRepeats: 2)
            b.branch_times(rand, pokey_pounce, 2, 1.0);
            b.branch(rand, sticky_shot, MoveRepeatType::CannotRepeat, 1.0);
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
