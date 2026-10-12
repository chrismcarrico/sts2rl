// PORT-STATUS: done
//! `Crusher` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Crusher.cs`
//
// Hooks overridden in C#: AfterCurrentHpChanged, BeforeDeath
// Other overrides: DeathSfx, AssetPaths, ShouldFadeAfterDeath, ShouldDisappearFromDoom, DeathAnimLengthOverride, MinInitialHp, MaxInitialHp, GenerateMoveStateMachine, AfterAddedToRoom
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Crusher : MonsterModel
// {
//     public const string deathVfxPath = "vfx/monsters/kaiser_crab_boss_explosion";
//     private const string _attackSlamSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_slam";
//     private const string _attackScoopSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_scoop";
//     private const string _attackScissorSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_scissor";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_buff";
//     private const string _slamSfx = "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_attack_slam";
//     private NKaiserCrabBossBackground? _background;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_die";
//     public override IEnumerable<string> AssetPaths
//     {
//         get
//         {
//             int num = 1;
//             List<string> list = new List<string>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<string> span = CollectionsMarshal.AsSpan(list);
//             int index = 0;
//             span[index] = SceneHelper.GetScenePath("vfx/monsters/kaiser_crab_boss_explosion");
//             List<string> first = list;
//             return first.Concat(base.AssetPaths);
//         }
//     }
//     public override bool ShouldFadeAfterDeath => false;
//     public override bool ShouldDisappearFromDoom => false;
//     public override float DeathAnimLengthOverride => 2.5f;
//     private NKaiserCrabBossBackground Background
//     {
//         get
//         {
//             AssertMutable();
//             if (_background == null)
//             {
//                 Control control = NCombatRoom.Instance?.Background ?? NBestiary.Instance?.Layout ?? throw new InvalidOperationException();
//                 _background = control.GetNode<NKaiserCrabBossBackground>("%KaiserCrab");
//             }
//             return _background;
//         }
//     }
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 219, 209);
//     public override int MaxInitialHp => MinInitialHp;
//     private int ThrashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 12);
//     private int EnlargingStrikeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 4);
//     private int BugStingDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private int BugStingTimes => 2;
//     private int AdaptStrengthGain => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     private int GuardedStrikeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 12);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("THRASH_MOVE", ThrashMove, new SingleAttackIntent(ThrashDamage));
//         MoveState moveState2 = new MoveState("ENLARGING_STRIKE_MOVE", EnlargingStrikeMove, new SingleAttackIntent(EnlargingStrikeDamage));
//         MoveState moveState3 = new MoveState("BUG_STING_MOVE", BugStingMove, new MultiAttackIntent(BugStingDamage, BugStingTimes), new DebuffIntent());
//         MoveState moveState4 = new MoveState("ADAPT_MOVE", AdaptMove, new BuffIntent());
//         MoveState moveState5 = new MoveState("GUARDED_STRIKE_MOVE", GuardedStrikeMove, new SingleAttackIntent(GuardedStrikeDamage), new DefendIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<BackAttackLeftPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         await PowerCmd.Apply<CrabRagePower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         Background.SetVisible(visible: true);
//     }
//     public override Task AfterCurrentHpChanged(Creature creature, decimal delta)
//     {
//         if (creature != Creature || delta >= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         Background.PlayHurtAnim(NKaiserCrabBossBackground.ArmSide.Left);
//         return Task.CompletedTask;
//     }
//     public override Task BeforeDeath(Creature creature)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         NAudioManager.Instance.PlayOneShot(DeathSfx);
//         Background.PlayArmDeathAnim(NKaiserCrabBossBackground.ArmSide.Left);
//         if (CombatManager.Instance.IsOverOrEnding)
//         {
//             Background.PlayBodyDeathAnim();
//             NRunMusicController.Instance?.UpdateMusicParameter("kaiser_crab_progress", 5f);
//         }
//         else
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("kaiser_crab_progress", 2f);
//         }
//         return Task.CompletedTask;
//     }
//     private async Task ThrashMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_scoop");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Left, "attack_heavy", 1f);
//         await DamageCmd.Attack(ThrashDamage).FromMonster(this).WithHitFx("vfx/vfx_attack_blunt", "event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_attack_slam")
//             .Execute(null);
//     }
//     private async Task BugStingMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_scissor");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Left, "attack_double", 0.5f);
//         await DamageCmd.Attack(BugStingDamage).WithHitCount(BugStingTimes).FromMonster(this)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     private async Task AdaptMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_buff");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Left, "buff", 0.8f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, AdaptStrengthGain, Creature, null);
//     }
//     private async Task EnlargingStrikeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_slam");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Left, "attack_med", 0.65f);
//         await DamageCmd.Attack(EnlargingStrikeDamage).FromMonster(this).WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(null);
//     }
//     private async Task GuardedStrikeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/kaiser_crab/kaiser_crab_left_attack_slam");
//         await Background.PlayAttackAnim(NKaiserCrabBossBackground.ArmSide.Left, "attack_med", 0.65f);
//         await DamageCmd.Attack(GuardedStrikeDamage).FromMonster(this).WithHitFx("vfx/vfx_heavy_blunt", null, "heavy_attack.mp3")
//             .WithHitVfxSpawnedAtBase()
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, 18m, ValueProp.Move, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct Crusher;

const THRASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 12);
const ENLARGING_STRIKE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 4);
const BUG_STING_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const BUG_STING_TIMES: i32 = 2;
const ADAPT_STRENGTH_GAIN: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);
const GUARDED_STRIKE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 12);

// DROPPED(AfterCurrentHpChanged): background hurt animation.
// DROPPED(BeforeDeath): death SFX, background animations and music parameter.
impl Hooks<CreatureId> for Crusher {}

impl MonsterBehavior for Crusher {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let thrash = b.mv("THRASH_MOVE", thrash_move, vec![Intent::SingleAttack(THRASH_DAMAGE.into())]);
            let enlarging = b.mv("ENLARGING_STRIKE_MOVE", enlarging_strike_move, vec![Intent::SingleAttack(ENLARGING_STRIKE_DAMAGE.into())]);
            let sting = b.mv("BUG_STING_MOVE", bug_sting_move, vec![Intent::MultiAttack(BUG_STING_DAMAGE.into(), BUG_STING_TIMES.into()), Intent::Debuff]);
            let adapt = b.mv("ADAPT_MOVE", adapt_move, vec![Intent::Buff]);
            let guarded = b.mv("GUARDED_STRIKE_MOVE", guarded_strike_move, vec![Intent::SingleAttack(GUARDED_STRIKE_DAMAGE.into()), Intent::Defend]);
            b.follow(thrash, enlarging);
            b.follow(enlarging, sting);
            b.follow(sting, adapt);
            b.follow(adapt, guarded);
            b.follow(guarded, thrash);
            b.initial(thrash);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::BackAttackLeftPower, me, Dec::ONE, Some(me), None)?;
        PowerCmd::apply(cx, PowerId::CrabRagePower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}

fn thrash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(THRASH_DAMAGE), 1)
}

fn bug_sting_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(BUG_STING_DAMAGE), BUG_STING_TIMES)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, dec!(2), Some(me), None)?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, dec!(2), Some(me), None)?;
    Ok(())
}

fn adapt_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(ADAPT_STRENGTH_GAIN)), Some(me), None)?;
    Ok(())
}

fn enlarging_strike_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(ENLARGING_STRIKE_DAMAGE), 1)
}

fn guarded_strike_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(GUARDED_STRIKE_DAMAGE), 1)?;
    CreatureCmd::gain_block(cx, me, dec!(18), ValueProp::MOVE, None)?;
    Ok(())
}
