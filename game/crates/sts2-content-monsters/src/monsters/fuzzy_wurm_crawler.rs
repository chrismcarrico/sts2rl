// PORT-STATUS: done
//! `FuzzyWurmCrawler` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/FuzzyWurmCrawler.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class FuzzyWurmCrawler : MonsterModel
// {
//     private const string _firstAcidGoopMove = "FIRST_ACID_GOOP";
//     private const string _inhaleTrigger = "Inhale";
//     private bool _isPuffed;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 58, 55);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 59, 57);
//     private int AcidGoopDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 4);
//     private bool IsPuffed
//     {
//         get
//         {
//             return _isPuffed;
//         }
//         set
//         {
//             AssertMutable();
//             _isPuffed = value;
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("FIRST_ACID_GOOP", AcidGoop, new SingleAttackIntent(AcidGoopDamage));
//         MoveState moveState2 = new MoveState("ACID_GOOP", AcidGoop, new SingleAttackIntent(AcidGoopDamage));
//         MoveState moveState3 = (MoveState)(moveState.FollowUpState = new MoveState("INHALE", Inhale, new BuffIntent()));
//         moveState3.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task AcidGoop(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff && targets.Any())
//         {
//             NCreature creatureNode = Creature.GetCreatureNode();
//             if (creatureNode != null)
//             {
//                 Node2D specialNode = creatureNode.GetSpecialNode<Node2D>("Visuals/SpineBoneNode");
//                 if (specialNode != null)
//                 {
//                     specialNode.Position = Vector2.Left * (creatureNode.GlobalPosition.X - NCombatRoom.Instance.GetCreatureNode(targets.First()).GlobalPosition.X);
//                 }
//             }
//         }
//         IsPuffed = false;
//         await DamageCmd.Attack(AcidGoopDamage).FromMonster(this).WithAttackerAnim("Attack", 1f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task Inhale(IReadOnlyList<Creature> targets)
//     {
//         IsPuffed = true;
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Inhale", 0.6f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 7m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack");
//         AnimState animState3 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState4 = new AnimState("inhale");
//         AnimState nextState = new AnimState("idle_loop_puffed", isLooping: true);
//         AnimState animState5 = new AnimState("hurt_puffed");
//         AnimState state2 = new AnimState("die_puffed");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = nextState;
//         animState5.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Inhale", animState4);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("Dead", state, () => !IsPuffed);
//         creatureAnimator.AddAnyState("Dead", state2, () => IsPuffed);
//         creatureAnimator.AddAnyState("Hit", animState3, () => !IsPuffed);
//         creatureAnimator.AddAnyState("Hit", animState5, () => IsPuffed);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "FIRST_ACID_GOOP";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct FuzzyWurmCrawler;

const ACID_GOOP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 4);

// DROPPED: `_isPuffed`: written by the moves, read only by the animator.

impl Hooks<CreatureId> for FuzzyWurmCrawler {}

impl MonsterBehavior for FuzzyWurmCrawler {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let first_acid_goop = b.mv("FIRST_ACID_GOOP", acid_goop, vec![Intent::SingleAttack(ACID_GOOP_DAMAGE.into())]);
            let acid_goop_state = b.mv("ACID_GOOP", acid_goop, vec![Intent::SingleAttack(ACID_GOOP_DAMAGE.into())]);
            let inhale_state = b.mv("INHALE", inhale, vec![Intent::Buff]);
            b.follow(first_acid_goop, inhale_state);
            b.follow(inhale_state, acid_goop_state);
            b.follow(acid_goop_state, first_acid_goop);
            b.initial(first_acid_goop);
        })
    }
}

fn acid_goop(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(ACID_GOOP_DAMAGE))
}

fn inhale(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(7), Some(me), None)?;
    Ok(())
}
