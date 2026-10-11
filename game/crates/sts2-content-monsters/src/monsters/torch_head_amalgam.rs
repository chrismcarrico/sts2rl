// PORT-STATUS: done
//! `TorchHeadAmalgam` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TorchHeadAmalgam.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, OnDieToDoom, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TorchHeadAmalgam : MonsterModel
// {
//     private const int _soulBeamRepeat = 3;
//     private const string _debuffTrigger = "DebuffTrigger";
//     private const string _beamSfx = "event:/sfx/enemy/enemy_attacks/torch_head_amalgam/torch_head_amalgam_beam";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 211, 199);
//     public override int MaxInitialHp => MinInitialHp;
//     private int TackleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 18);
//     private int WeakTackleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 14);
//     private int SoulBeamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 8);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<MinionPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TACKLE_MOVE", TackleMove, new SingleAttackIntent(TackleDamage));
//         MoveState moveState2 = new MoveState("TACKLE_2_MOVE", TackleMove, new SingleAttackIntent(TackleDamage));
//         MoveState moveState3 = new MoveState("BEAM_MOVE", SoulBeamMove, new MultiAttackIntent(SoulBeamDamage, 3));
//         MoveState moveState4 = new MoveState("TACKLE_3_MOVE", WeakTackleMove, new SingleAttackIntent(WeakTackleDamage));
//         MoveState moveState5 = new MoveState("TACKLE_4_MOVE", WeakTackleMove, new SingleAttackIntent(WeakTackleDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState3;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public override void OnDieToDoom()
//     {
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = Creature.GetCreatureNode();
//             if (creatureNode != null)
//             {
//                 creatureNode.GetSpecialNode<Node2D>("Visuals/torch1Slot/fire1_small_green/light_small")?.SetVisible(visible: false);
//                 creatureNode.GetSpecialNode<Node2D>("Visuals/torch2Slot/fire2_small_green/light_small")?.SetVisible(visible: false);
//                 creatureNode.GetSpecialNode<Node2D>("Visuals/torch3Slot/fire3_small_green/light_small")?.SetVisible(visible: false);
//             }
//         }
//     }
//     private async Task TackleMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(TackleDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task WeakTackleMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(WeakTackleDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task SoulBeamMove(IReadOnlyList<Creature> targets)
//     {
//         NCreature creatureNode = Creature.GetCreatureNode();
//         Node2D node2D = creatureNode?.GetSpecialNode<Node2D>("Visuals/LaserControlBone");
//         if (node2D != null && creatureNode != null)
//         {
//             if (targets.Count > 0)
//             {
//                 NCreature creatureNode2 = targets[0].GetCreatureNode();
//                 if (creatureNode2 != null)
//                 {
//                     node2D.Position += Vector2.Left * (creatureNode2.GlobalPosition.X - creatureNode.GlobalPosition.X + 3000f);
//                 }
//             }
//             else
//             {
//                 node2D.Position += Vector2.Left * 3000f;
//             }
//         }
//         await DamageCmd.Attack(SoulBeamDamage).WithHitCount(3).FromMonster(this)
//             .WithAttackerAnim("DebuffTrigger", 0.8f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/torch_head_amalgam/torch_head_amalgam_beam")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("DebuffTrigger", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct TorchHeadAmalgam;

const SOUL_BEAM_REPEAT: i32 = 3;
const TACKLE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 18);
const WEAK_TACKLE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 14);
const SOUL_BEAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 8);

impl Hooks<CreatureId> for TorchHeadAmalgam {}

impl MonsterBehavior for TorchHeadAmalgam {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let tackle = b.mv("TACKLE_MOVE", tackle_move, vec![Intent::SingleAttack(TACKLE_DAMAGE.into())]);
            let tackle2 = b.mv("TACKLE_2_MOVE", tackle_move, vec![Intent::SingleAttack(TACKLE_DAMAGE.into())]);
            let beam = b.mv("BEAM_MOVE", soul_beam_move, vec![Intent::MultiAttack(SOUL_BEAM_DAMAGE.into(), SOUL_BEAM_REPEAT.into())]);
            let tackle3 = b.mv("TACKLE_3_MOVE", weak_tackle_move, vec![Intent::SingleAttack(WEAK_TACKLE_DAMAGE.into())]);
            let tackle4 = b.mv("TACKLE_4_MOVE", weak_tackle_move, vec![Intent::SingleAttack(WEAK_TACKLE_DAMAGE.into())]);
            b.follow(tackle, tackle2);
            b.follow(tackle2, beam);
            b.follow(beam, tackle3);
            b.follow(tackle3, tackle4);
            b.follow(tackle4, beam);
            b.initial(tackle);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::MinionPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
    // DROPPED: OnDieToDoom: hides light nodes.
}

fn tackle_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(TACKLE_DAMAGE))
}

fn weak_tackle_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(WEAK_TACKLE_DAMAGE))
}

fn soul_beam_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SOUL_BEAM_DAMAGE), SOUL_BEAM_REPEAT)
}
