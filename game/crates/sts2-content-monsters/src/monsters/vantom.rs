// PORT-STATUS: done
//! `Vantom` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Vantom.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, ShouldDisappearFromDoom, AfterAddedToRoom, SetupSkins, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Vantom : MonsterModel
// {
//     private const string _vantomCustomTrackName = "vantom_progress";
//     private const int _inkyLanceRepeat = 2;
//     private const int _dismemberWounds = 3;
//     private const int _prepareStrength = 2;
//     private const string _chargeUpTrigger = "CHARGE_UP";
//     private const string _buffTrigger = "BUFF";
//     private const string _debuffTrigger = "DEBUFF";
//     private const string _attackDoubleTrigger = "ATTACK_DOUBLE";
//     private const string _heavyAttackTrigger = "ATTACK_HEAVY";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/vantom/vantom_buff";
//     private const string _dismemberSfx = "event:/sfx/enemy/enemy_attacks/vantom/vantom_dismember";
//     private const string _extend1Sfx = "event:/sfx/enemy/enemy_attacks/vantom/vantom_extend_1";
//     private const string _extend2Sfx = "event:/sfx/enemy/enemy_attacks/vantom/vantom_extend_2";
//     private const string _extend3Sfx = "event:/sfx/enemy/enemy_attacks/vantom/vantom_extend_2";
//     private const string _inkyLanceSfx = "event:/sfx/enemy/enemy_attacks/vantom/vantom_inky_lance";
//     private Tween? _scaleTween;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 183, 173);
//     public int SlipperyAmt => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 9, 8);
//     public override int MaxInitialHp => MinInitialHp;
//     private int InkBlotDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int InkyLanceDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private int DismemberDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 30, 26);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override bool ShouldDisappearFromDoom => false;
//     private Tween? ScaleTween
//     {
//         get
//         {
//             return _scaleTween;
//         }
//         set
//         {
//             AssertMutable();
//             _scaleTween = value;
//         }
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SlipperyPower>(new ThrowingPlayerChoiceContext(), Creature, SlipperyAmt, Creature, null);
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         NRunMusicController.Instance?.UpdateMusicParameter("vantom_progress", 5f);
//         return Task.CompletedTask;
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaAnimationState animationState = spine.GetAnimationState();
//         animationState.SetAnimation("_tracks/charge_up_1", loop: false, 1);
//         animationState.AddAnimation("_tracks/charged_1", 0f, loop: true, 1);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("INK_BLOT_MOVE", InkBlotMove, new SingleAttackIntent(InkBlotDamage));
//         MoveState moveState2 = new MoveState("INKY_LANCE_MOVE", InkyLanceMove, new MultiAttackIntent(InkyLanceDamage, 2));
//         MoveState moveState3 = new MoveState("DISMEMBER_MOVE", DismemberMove, new SingleAttackIntent(DismemberDamage), new StatusIntent(3));
//         MoveState moveState4 = new MoveState("PREPARE_MOVE", PrepareMove, new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task InkBlotMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(InkBlotDamage).FromMonster(this).WithAttackerAnim("Attack", 0.35f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/vantom/vantom_inky_lance")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         if (TestMode.IsOff && Creature.IsAlive)
//         {
//             await Cmd.CustomScaledWait(1f, 1f);
//             NRunMusicController.Instance?.UpdateMusicParameter("vantom_progress", 1f);
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/vantom/vantom_extend_2");
//             await CreatureCmd.TriggerAnim(Creature, "CHARGE_UP", 0.15f);
//             MegaAnimationState megaAnimationState = (NCombatRoom.Instance?.GetCreatureNode(Creature))?.SpineAnimation.GetAnimationState();
//             megaAnimationState?.SetAnimation("_tracks/charge_up_2", loop: false, 1);
//             megaAnimationState?.AddAnimation("_tracks/charged_2", 0f, loop: true, 1);
//         }
//     }
//     private async Task InkyLanceMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(InkyLanceDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("ATTACK_DOUBLE", 0.4f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/vantom/vantom_inky_lance")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         if (TestMode.IsOff && Creature.IsAlive)
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("vantom_progress", 2f);
//             await Cmd.CustomScaledWait(1f, 1f);
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/vantom/vantom_extend_2");
//             MegaAnimationState megaAnimationState = (NCombatRoom.Instance?.GetCreatureNode(Creature))?.SpineAnimation.GetAnimationState();
//             megaAnimationState?.SetAnimation("_tracks/charge_up_3", loop: false, 1);
//             megaAnimationState?.AddAnimation("_tracks/charged_3", 0f, loop: true, 1);
//             await CreatureCmd.TriggerAnim(Creature, "CHARGE_UP", 0.15f);
//         }
//     }
//     private async Task DismemberMove(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff && Creature.IsAlive)
//         {
//             MegaAnimationState megaAnimationState = (NCombatRoom.Instance?.GetCreatureNode(Creature))?.SpineAnimation.GetAnimationState();
//             megaAnimationState?.SetAnimation("_tracks/attack_heavy", loop: false, 1);
//             megaAnimationState?.AddAnimation("_tracks/charged_0", 0f, loop: true, 1);
//         }
//         NRunMusicController.Instance?.UpdateMusicParameter("vantom_progress", 3f);
//         await CreatureCmd.TriggerAnim(Creature, "ATTACK_HEAVY", 0f);
//         await Cmd.Wait(0.25f);
//         NCombatRoom.Instance?.RadialBlur(VfxPosition.Left);
//         NGame.Instance?.ScreenShake(ShakeStrength.Strong, ShakeDuration.Normal, 180f + MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat(-10f, 10f));
//         await DamageCmd.Attack(DismemberDamage).FromMonster(this).WithNoAttackerAnim()
//             .WithHitFx("vfx/vfx_giant_horizontal_slash", "event:/sfx/enemy/enemy_attacks/vantom/vantom_dismember")
//             .Execute(null);
//         NGame.Instance?.DoHitStop(ShakeStrength.Weak, ShakeDuration.Short);
//         await Cmd.Wait(0.5f);
//         await CardPileCmd.AddToCombatAndPreview<Wound>(targets, PileType.Discard, 3, null);
//     }
//     private async Task PrepareMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/vantom/vantom_buff");
//         await CreatureCmd.TriggerAnim(Creature, "BUFF", 0.6f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//         if (TestMode.IsOff && Creature.IsAlive)
//         {
//             await Cmd.CustomScaledWait(1f, 1f);
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/vantom/vantom_extend_1");
//             MegaAnimationState megaAnimationState = (NCombatRoom.Instance?.GetCreatureNode(Creature))?.SpineAnimation.GetAnimationState();
//             megaAnimationState?.SetAnimation("_tracks/charge_up_1", loop: false, 1);
//             megaAnimationState?.AddAnimation("_tracks/charged_1", 0f, loop: true, 1);
//             await CreatureCmd.TriggerAnim(Creature, "CHARGE_UP", 0.25f);
//             NRunMusicController.Instance?.UpdateMusicParameter("vantom_progress", 1f);
//         }
//     }
//     public void ScaleTo(float scale, float duration)
//     {
//         Node2D node2D = Creature.GetCreatureNode()?.GetSpecialNode<Node2D>("Visuals/ScalingBone");
//         if (node2D != null)
//         {
//             ScaleTween?.FastForwardToCompletion();
//             ScaleTween = node2D.CreateTween();
//             ScaleTween.TweenProperty(node2D, "scale", Vector2.One * scale, duration).SetEase(Tween.EaseType.InOut).SetTrans(Tween.TransitionType.Sine);
//         }
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("debuff");
//         AnimState animState4 = new AnimState("attack_double");
//         AnimState animState5 = new AnimState("attack");
//         AnimState animState6 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState7 = new AnimState("charge_up");
//         AnimState animState8 = new AnimState("attack_heavy");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = animState;
//         animState7.NextState = animState;
//         animState8.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("CHARGE_UP", animState7);
//         creatureAnimator.AddAnyState("ATTACK_HEAVY", animState8);
//         creatureAnimator.AddAnyState("BUFF", animState2);
//         creatureAnimator.AddAnyState("Attack", animState5);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState6);
//         creatureAnimator.AddAnyState("DEBUFF", animState3);
//         creatureAnimator.AddAnyState("ATTACK_DOUBLE", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::{attack, multi_attack};

pub struct Vantom;

/// `SlipperyAmt`
const SLIPPERY_AMT: AscValue = AscValue::new(Ascension::ToughEnemies, 9, 8);
const INK_BLOT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const INKY_LANCE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const DISMEMBER_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 30, 26);
/// `_inkyLanceRepeat`
const INKY_LANCE_REPEAT: i32 = 2;
/// `_dismemberWounds`
const DISMEMBER_WOUNDS: i32 = 3;
/// `_prepareStrength`
const PREPARE_STRENGTH: i32 = 2;

// DROPPED(AfterDeath): only updates the music parameter.
// DROPPED: `ScaleTo` / `_scaleTween` (called by `ShrinkPower`): node scaling.
impl Hooks<CreatureId> for Vantom {}

impl MonsterBehavior for Vantom {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let ink_blot = b.mv("INK_BLOT_MOVE", ink_blot_move, vec![Intent::SingleAttack(INK_BLOT_DAMAGE.into())]);
            let inky_lance = b.mv("INKY_LANCE_MOVE", inky_lance_move, vec![Intent::MultiAttack(INKY_LANCE_DAMAGE.into(), INKY_LANCE_REPEAT.into())]);
            let dismember = b.mv("DISMEMBER_MOVE", dismember_move, vec![Intent::SingleAttack(DISMEMBER_DAMAGE.into()), Intent::Status(DISMEMBER_WOUNDS.into())]);
            let prepare = b.mv("PREPARE_MOVE", prepare_move, vec![Intent::Buff]);
            b.follow(ink_blot, inky_lance);
            b.follow(inky_lance, dismember);
            b.follow(dismember, prepare);
            b.follow(prepare, ink_blot);
            b.initial(ink_blot);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::SlipperyPower, me, Dec::from_i32(cx.asc(SLIPPERY_AMT)), Some(me), None)?;
        Ok(())
    }

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}

fn ink_blot_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(INK_BLOT_DAMAGE))
}

fn inky_lance_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(INKY_LANCE_DAMAGE), INKY_LANCE_REPEAT)
}

fn dismember_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(DISMEMBER_DAMAGE))?;
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Wound, PileType::Discard, DISMEMBER_WOUNDS)?;
    Ok(())
}

fn prepare_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(PREPARE_STRENGTH), Some(me), None)?;
    Ok(())
}
