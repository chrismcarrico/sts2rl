// PORT-STATUS: done
//! `LagavulinMatriarch` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/LagavulinMatriarch.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterDeath
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, SetupSkins, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary, GenerateBestiaryMoveList
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class LagavulinMatriarch : MonsterModel
// {
//     private const string _sleepMoveId = "SLEEP_MOVE";
//     public const string slashMoveId = "SLASH_MOVE";
//     private const string _sleepTrigger = "Sleep";
//     public const string wakeTrigger = "Wake";
//     private const string _attackHeavyTrigger = "AttackHeavy";
//     private const string _attackDoubleTrigger = "AttackDouble";
//     private const string _slamSfx = "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_slam";
//     private const string _castSfx = "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_cast";
//     public const string awakenSfx = "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_awaken";
//     private const string _attackStabSfx = "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_attack_stab";
//     private bool _isAwake;
//     private bool _isShellAwake;
//     private NSleepingVfx? _sleepingVfx;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 233, 222);
//     public override int MaxInitialHp => MinInitialHp;
//     private int SlashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 21, 19);
//     private int Slash2Damage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 12);
//     private int Slash2Block => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 14, 12);
//     private int DisembowelDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 10, 9);
//     private int DisembowelRepeat => 2;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.ArmorBig;
//     public bool IsAwake
//     {
//         get
//         {
//             return _isAwake;
//         }
//         set
//         {
//             AssertMutable();
//             _isAwake = value;
//         }
//     }
//     public bool IsShellAwake
//     {
//         get
//         {
//             return _isShellAwake;
//         }
//         set
//         {
//             AssertMutable();
//             _isShellAwake = value;
//         }
//     }
//     private NSleepingVfx? SleepingVfx
//     {
//         get
//         {
//             return _sleepingVfx;
//         }
//         set
//         {
//             AssertMutable();
//             _sleepingVfx = value;
//         }
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         spine.GetAnimationState().SetAnimation("_tracks/eyes_closed_loop", loop: true, 1);
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await Sleep();
//     }
//     private async Task Sleep()
//     {
//         IsAwake = false;
//         await CreatureCmd.TriggerAnim(Creature, "Sleep", 0f);
//         await PowerCmd.Apply<PlatingPower>(new ThrowingPlayerChoiceContext(), Creature, 12m, Creature, null);
//         await PowerCmd.Apply<AsleepPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//         Marker2D marker2D = Creature.GetCreatureNode()?.GetSpecialNode<Marker2D>("%SleepVfxPos");
//         if (marker2D != null)
//         {
//             SleepingVfx = NSleepingVfx.Create(marker2D.GlobalPosition);
//             marker2D.AddChildSafely(SleepingVfx);
//             SleepingVfx.Position = Vector2.Zero;
//         }
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         SleepingVfx?.Stop();
//         SleepingVfx = null;
//         if (Creature.CurrentHp <= Creature.MaxHp / 2 && !IsShellAwake)
//         {
//             NCreature creatureNode = Creature.GetCreatureNode();
//             creatureNode?.SpineAnimation.SetAnimation("_tracks/eyes_open", loop: false, 1);
//             creatureNode?.SpineAnimation.AddAnimation("_tracks/eyes_open_loop", 0f, loop: true, 1);
//             IsShellAwake = true;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         Creature.GetCreatureNode()?.SpineAnimation.SetAnimation("_tracks/eyes_dead", loop: false, 1);
//         SleepingVfx?.Stop();
//         SleepingVfx = null;
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SLEEP_MOVE", SleepMove, new SleepIntent());
//         MoveState moveState2 = new MoveState("SLASH_MOVE", SlashMove, new SingleAttackIntent(SlashDamage));
//         MoveState moveState3 = new MoveState("SLASH2_MOVE", Slash2Move, new SingleAttackIntent(Slash2Damage), new DefendIntent());
//         MoveState moveState4 = new MoveState("DISEMBOWEL_MOVE", DisembowelMove, new MultiAttackIntent(DisembowelDamage, DisembowelRepeat));
//         MoveState moveState5 = new MoveState("SOUL_SIPHON_MOVE", SoulSiphonMove, new DebuffIntent(), new BuffIntent());
//         ConditionalBranchState conditionalBranchState = (ConditionalBranchState)(moveState.FollowUpState = new ConditionalBranchState("SLEEP_BRANCH"));
//         moveState2.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState2;
//         conditionalBranchState.AddState(moveState, () => Creature.HasPower<AsleepPower>());
//         conditionalBranchState.AddState(moveState2, () => !Creature.HasPower<AsleepPower>());
//         list.Add(conditionalBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState5);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private Task SleepMove(IReadOnlyList<Creature> targets)
//     {
//         return Task.CompletedTask;
//     }
//     public async Task WakeUpMove(IReadOnlyList<Creature> _)
//     {
//         if (!_isAwake)
//         {
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_awaken");
//             await CreatureCmd.TriggerAnim(Creature, "Wake", 0.6f);
//             SleepingVfx?.Stop();
//             SleepingVfx = null;
//             IsAwake = true;
//         }
//     }
//     private async Task SlashMove(IReadOnlyList<Creature> targets)
//     {
//         SleepingVfx?.Stop();
//         SleepingVfx = null;
//         await DamageCmd.Attack(SlashDamage).FromMonster(this).WithAttackerAnim("AttackHeavy", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_slam")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task Slash2Move(IReadOnlyList<Creature> targets)
//     {
//         SleepingVfx?.Stop();
//         SleepingVfx = null;
//         await DamageCmd.Attack(Slash2Damage).FromMonster(this).WithAttackerAnim("AttackHeavy", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_slam")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, Slash2Block, ValueProp.Move, null);
//     }
//     private async Task DisembowelMove(IReadOnlyList<Creature> targets)
//     {
//         SleepingVfx?.Stop();
//         SleepingVfx = null;
//         await DamageCmd.Attack(DisembowelDamage).WithHitCount(DisembowelRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackDouble", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_attack_stab")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SoulSiphonMove(IReadOnlyList<Creature> targets)
//     {
//         SleepingVfx?.Stop();
//         SleepingVfx = null;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/lagavulin_matriarch/lagavulin_matriarch_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), targets, -2m, Creature, null);
//         await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), targets, -2m, Creature, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState state = new AnimState("sleep_loop", isLooping: true);
//         AnimState animState = new AnimState("hurt_sleeping");
//         AnimState animState2 = new AnimState("wake_up");
//         AnimState animState3 = new AnimState("idle_loop", isLooping: true);
//         AnimState animState4 = new AnimState("cast");
//         AnimState animState5 = new AnimState("attack_heavy");
//         AnimState animState6 = new AnimState("attack_double");
//         AnimState animState7 = new AnimState("hurt");
//         AnimState state2 = new AnimState("die");
//         animState.NextState = animState2;
//         animState2.NextState = animState3;
//         animState4.NextState = animState3;
//         animState5.NextState = animState3;
//         animState6.NextState = animState3;
//         animState7.NextState = animState3;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState3, controller);
//         creatureAnimator.AddAnyState("Sleep", state);
//         creatureAnimator.AddAnyState("Wake", animState2, () => !IsAwake);
//         creatureAnimator.AddAnyState("Cast", animState4);
//         creatureAnimator.AddAnyState("AttackHeavy", animState5);
//         creatureAnimator.AddAnyState("AttackDouble", animState6);
//         creatureAnimator.AddAnyState("Dead", state2);
//         creatureAnimator.AddAnyState("Hit", animState7, () => IsAwake);
//         creatureAnimator.AddAnyState("Hit", animState, () => !IsAwake);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "SLEEP_MOVE";
//     }
//     public override List<BestiaryMonsterMove> GenerateBestiaryMoveList(NCreatureVisuals? creatureVisuals)
//     {
//         List<BestiaryMonsterMove> list = base.GenerateBestiaryMoveList(creatureVisuals);
//         list.Insert(0, BestiaryMonsterMove.FromAction(GetBestiaryMoveName("SLEEP"), Sleep));
//         list.Insert(1, BestiaryMonsterMove.FromNonStateMove(GetBestiaryMoveName("WAKE_UP"), WakeUpMove));
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LagavulinMatriarch;

/// `_isAwake` (also written by `AsleepPower`).
pub const IS_AWAKE: usize = 0;

/// Name under which `WakeUpMove` is registered as a custom stun move (used by `AsleepPower`).
pub const WAKE_UP_MOVE: &str = "LagavulinMatriarch.WakeUpMove";

const SLASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 21, 19);
const SLASH2_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 12);
const SLASH2_BLOCK: AscValue = AscValue::new(Ascension::ToughEnemies, 14, 12);
const DISEMBOWEL_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 10, 9);
const DISEMBOWEL_REPEAT: i32 = 2;

// DROPPED(AfterDamageReceived): only stops the sleeping VFX and switches the eye animation track
//   (`_isShellAwake` is read nowhere else).
// DROPPED(AfterDeath): animation track and VFX only.
// DROPPED: _sleepingVfx, _isShellAwake: presentation.
impl Hooks<CreatureId> for LagavulinMatriarch {}

fn is_asleep(g: &Game, me: CreatureId) -> bool {
    g.has_power(me, PowerId::AsleepPower)
}
fn is_not_asleep(g: &Game, me: CreatureId) -> bool {
    !g.has_power(me, PowerId::AsleepPower)
}

impl MonsterBehavior for LagavulinMatriarch {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let sleep = b.mv("SLEEP_MOVE", sleep_move, vec![Intent::Sleep]);
            let slash = b.mv("SLASH_MOVE", slash_move, vec![Intent::SingleAttack(SLASH_DAMAGE.into())]);
            let slash2 = b.mv("SLASH2_MOVE", slash2_move, vec![Intent::SingleAttack(SLASH2_DAMAGE.into()), Intent::Defend]);
            let disembowel = b.mv("DISEMBOWEL_MOVE", disembowel_move, vec![Intent::MultiAttack(DISEMBOWEL_DAMAGE.into(), DISEMBOWEL_REPEAT.into())]);
            let soul_siphon = b.mv("SOUL_SIPHON_MOVE", soul_siphon_move, vec![Intent::Debuff, Intent::Buff]);
            let sleep_branch = b.conditional("SLEEP_BRANCH");
            b.follow(sleep, sleep_branch);
            b.follow(slash, disembowel);
            b.follow(disembowel, slash2);
            b.follow(slash2, soul_siphon);
            b.follow(soul_siphon, slash);
            b.cond(sleep_branch, sleep, is_asleep);
            b.cond(sleep_branch, slash, is_not_asleep);
            b.initial(sleep);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        sleep(cx, me)
    }
}

/// `Sleep()`
fn sleep(cx: &mut Cx, me: CreatureId) -> R {
    cx.monster_mut(me).state[IS_AWAKE] = 0;
    PowerCmd::apply(cx, PowerId::PlatingPower, me, dec!(12), Some(me), None)?;
    PowerCmd::apply(cx, PowerId::AsleepPower, me, dec!(3), Some(me), None)?;
    Ok(())
}

fn sleep_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}

/// `WakeUpMove(_)`: the stun move `AsleepPower` installs when the Matriarch is hit awake.
pub fn wake_up_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    if cx.monster(me).state[IS_AWAKE] == 0 {
        cx.monster_mut(me).state[IS_AWAKE] = 1;
    }
    Ok(())
}

fn slash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SLASH_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn slash2_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SLASH2_DAMAGE))).from_monster(me).execute(cx)?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(SLASH2_BLOCK)), ValueProp::MOVE, None)?;
    Ok(())
}

fn disembowel_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(DISEMBOWEL_DAMAGE))).with_hit_count(DISEMBOWEL_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}

fn soul_siphon_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::StrengthPower, targets, dec!(-2), Some(me), None)?;
    PowerCmd::apply_all(cx, PowerId::DexterityPower, targets, dec!(-2), Some(me), None)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, dec!(2), Some(me), None)?;
    Ok(())
}
