// PORT-STATUS: done
//! `CeremonialBeast` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/CeremonialBeast.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, ShouldDisappearFromDoom, ShouldFadeAfterDeath, DeathSfx, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary, GenerateBestiaryMoveList
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class CeremonialBeast : MonsterModel
// {
//     private const string _stunMove = "STUN_MOVE";
//     private const string _plowTrigger = "Plow";
//     private const string _plowEndTrigger = "EndPlow";
//     private const string _stunTrigger = "Stun";
//     private const string _unStunTrigger = "Unstun";
//     private const string _plowHitTrigger = "PlowHit";
//     private const string _plowSfx = "event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_plow";
//     private const string _plowEndSfx = "event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_plow_end";
//     private const string _shrillSfx = "event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_shrill";
//     private const string _stunSfx = "event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_stun";
//     private bool _isStunnedByPlowRemoval;
//     private bool _isInSecondPhase;
//     private bool _inMidCharge;
//     private MoveState _beastCryState;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 262, 252);
//     public override int MaxInitialHp => MinInitialHp;
//     private int PlowAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 160, 150);
//     private int PlowDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 20, 18);
//     private int PlowStrength => 2;
//     private int StompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 15);
//     private int CrushDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 17);
//     private int CrushStrength => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     public override bool ShouldDisappearFromDoom => false;
//     public override bool ShouldFadeAfterDeath => false;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_die";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Fur;
//     private bool IsStunnedByPlowRemoval
//     {
//         get
//         {
//             return _isStunnedByPlowRemoval;
//         }
//         set
//         {
//             AssertMutable();
//             _isStunnedByPlowRemoval = value;
//         }
//     }
//     public bool IsInSecondPhase
//     {
//         get
//         {
//             return _isInSecondPhase;
//         }
//         private set
//         {
//             AssertMutable();
//             _isInSecondPhase = value;
//         }
//     }
//     private bool ShouldPlayRegularHurtAnim
//     {
//         get
//         {
//             if (!IsStunnedByPlowRemoval)
//             {
//                 return !InMidCharge;
//             }
//             return false;
//         }
//     }
//     private bool InMidCharge
//     {
//         get
//         {
//             return _inMidCharge;
//         }
//         set
//         {
//             AssertMutable();
//             _inMidCharge = value;
//         }
//     }
//     public MoveState BeastCryState
//     {
//         get
//         {
//             return _beastCryState;
//         }
//         set
//         {
//             AssertMutable();
//             _beastCryState = value;
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("STAMP_MOVE", StampMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("PLOW_MOVE", PlowMove, new SingleAttackIntent(PlowDamage), new BuffIntent());
//         MoveState moveState3 = new MoveState("STUN_MOVE", StunnedMove, new StunIntent())
//         {
//             MustPerformOnceBeforeTransitioning = true
//         };
//         BeastCryState = new MoveState("BEAST_CRY_MOVE", BeastCryMove, new DebuffIntent());
//         MoveState moveState4 = new MoveState("STOMP_MOVE", StompMove, new SingleAttackIntent(StompDamage));
//         MoveState moveState5 = new MoveState("CRUSH_MOVE", CrushMove, new SingleAttackIntent(CrushDamage), new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState2;
//         moveState3.FollowUpState = BeastCryState;
//         BeastCryState.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = BeastCryState;
//         list.Add(moveState2);
//         list.Add(moveState);
//         list.Add(moveState3);
//         list.Add(BeastCryState);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task StampMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(AttackSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Attack", 0.6f);
//         await Cmd.CustomScaledWait(0f, 0.4f);
//         await PowerCmd.Apply<PlowPower>(new ThrowingPlayerChoiceContext(), Creature, PlowAmount, Creature, null);
//     }
//     private async Task PlowMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_plow");
//         InMidCharge = true;
//         await CreatureCmd.TriggerAnim(Creature, "Plow", 0f);
//         await Cmd.Wait(0.5f);
//         Creature.GetVfxContainer()?.AddChildSafely(NHorizontalLinesVfx.Create(new Color("BFFFC880"), 1.2000000476837158, movingRightwards: false));
//         await Cmd.Wait(0.5f);
//         NCombatRoom.Instance?.RadialBlur(VfxPosition.Left);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_attack_blunt");
//         {
//             if (enumerator.MoveNext())
//             {
//                 Creature current = enumerator.Current;
//                 current.GetVfxContainer()?.AddChildSafely(NLineBurstVfx.Create(current));
//             }
//         }
//         NGame.Instance?.ScreenShake(ShakeStrength.Strong, ShakeDuration.Normal, 180f + MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat(-10f, 10f));
//         await DamageCmd.Attack(PlowDamage).FromMonster(this).WithNoAttackerAnim()
//             .Execute(null);
//         NGame.Instance?.DoHitStop(ShakeStrength.Strong, ShakeDuration.Normal);
//         InMidCharge = false;
//         await Cmd.Wait(0.2f);
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_plow_end");
//         await CreatureCmd.TriggerAnim(Creature, "EndPlow", 0f);
//         await Cmd.Wait(0.5f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, PlowStrength, Creature, null);
//     }
//     public async Task SetStunned()
//     {
//         IsStunnedByPlowRemoval = true;
//         IsInSecondPhase = true;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_stun");
//         await CreatureCmd.TriggerAnim(Creature, "Stun", 0.6f);
//     }
//     public async Task StunnedMove(IReadOnlyList<Creature> targets)
//     {
//         IsStunnedByPlowRemoval = false;
//         await CreatureCmd.TriggerAnim(Creature, "Unstun", 0.6f);
//     }
//     private async Task BeastCryMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/ceremonial_beast/ceremonial_beast_shrill");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0f);
//         await Cmd.Wait(0.3f);
//         VfxCmd.PlayOnCreatureCenter(Creature, "vfx/vfx_scream");
//         await Cmd.Wait(0.75f);
//         await PowerCmd.Apply<RingingPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task StompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StompDamage).FromMonster(this).WithAttackerAnim("Attack", 1f)
//             .WithAttackerFx(null, AttackSfx)
//             .AfterAttackerAnim(() =>
//             {
//                 NGame.Instance?.ScreenShake(ShakeStrength.Strong, ShakeDuration.Normal, 180f + MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat(-10f, 10f));
//                 return Task.CompletedTask;
//             })
//             .WithHitFx("vfx/vfx_attack_slash")
//             .WithHitVfxNode((Creature _) => NSpikeSplashVfx.Create(Creature, VfxColor.Cyan))
//             .Execute(null);
//     }
//     private async Task CrushMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(AttackSfx);
//         await DamageCmd.Attack(CrushDamage).FromMonster(this).WithAttackerAnim("Attack", 1f)
//             .WithAttackerFx(null, AttackSfx)
//             .AfterAttackerAnim(() =>
//             {
//                 NGame.Instance?.ScreenShake(ShakeStrength.Strong, ShakeDuration.Normal, 180f + MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat(-10f, 10f));
//                 return Task.CompletedTask;
//             })
//             .WithHitFx("vfx/vfx_attack_slash")
//             .WithHitVfxNode((Creature _) => NSpikeSplashVfx.Create(Creature, VfxColor.Cyan))
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, CrushStrength, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("shrill");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("plow");
//         AnimState animState5 = new AnimState("plow_end");
//         AnimState state = new AnimState("plow_end_die");
//         AnimState animState6 = new AnimState("stun");
//         AnimState animState7 = new AnimState("stun_loop", isLooping: true);
//         AnimState animState8 = new AnimState("wake_up");
//         AnimState animState9 = new AnimState("hurt");
//         AnimState state2 = new AnimState("die");
//         animState.AddBranch("Plow", animState4);
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState9.NextState = animState;
//         animState4.AddBranch("EndPlow", animState5);
//         animState5.NextState = animState;
//         animState6.NextState = animState7;
//         animState8.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Unstun", animState8);
//         creatureAnimator.AddAnyState("Dead", state2, () => !InMidCharge);
//         creatureAnimator.AddAnyState("Dead", state, () => InMidCharge);
//         animState.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState2.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState9.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState3.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState6.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState7.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState8.AddBranch("Hit", animState9, () => ShouldPlayRegularHurtAnim);
//         animState.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         animState2.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         animState9.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         animState3.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         animState6.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         animState7.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         animState8.AddBranch("Hit", animState6, () => IsStunnedByPlowRemoval);
//         creatureAnimator.AddAnyState("Stun", animState6);
//         creatureAnimator.AddAnyState("Plow", animState4);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("PlowHit", animState9);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "STUN_MOVE";
//     }
//     public override List<BestiaryMonsterMove> GenerateBestiaryMoveList(NCreatureVisuals? creatureVisuals)
//     {
//         List<BestiaryMonsterMove> list = base.GenerateBestiaryMoveList(creatureVisuals);
//         list.Insert(2, BestiaryMonsterMove.FromStun(SetStunned));
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct CeremonialBeast;

/// `IsInSecondPhase` (public getter; set by `SetStunned()`, which `PlowPower` calls).
pub const IS_IN_SECOND_PHASE: usize = 0;
// DROPPED: `_isStunnedByPlowRemoval`, `_inMidCharge`: only read by `ShouldPlayRegularHurtAnim` (animator).

/// Registered name of `StunnedMove`, the custom stun move `PlowPower` passes to `CreatureCmd.Stun`.
pub const STUNNED_MOVE: &str = "CeremonialBeast.StunnedMove";
/// `BeastCryState.StateId`: the follow-up `PlowPower` passes to `CreatureCmd.Stun`.
pub const BEAST_CRY_STATE_ID: &str = "BEAST_CRY_MOVE";

const PLOW_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 160, 150);
const PLOW_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 20, 18);
const PLOW_STRENGTH: i32 = 2;
const STOMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 15);
const CRUSH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 17);
const CRUSH_STRENGTH: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);

impl Hooks<CreatureId> for CeremonialBeast {}

impl MonsterBehavior for CeremonialBeast {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let stamp = b.mv("STAMP_MOVE", stamp_move, vec![Intent::Buff]);
            let plow = b.mv("PLOW_MOVE", plow_move, vec![Intent::SingleAttack(PLOW_DAMAGE.into()), Intent::Buff]);
            // Never reached through the graph: `PlowPower` stuns with `CreatureCmd.Stun(Owner, StunnedMove, BEAST_CRY_MOVE)`.
            let stun = b.mv("STUN_MOVE", stunned_move, vec![Intent::Stun]);
            b.must_perform_once(stun);
            let beast_cry = b.mv(BEAST_CRY_STATE_ID, beast_cry_move, vec![Intent::Debuff]);
            let stomp = b.mv("STOMP_MOVE", stomp_move, vec![Intent::SingleAttack(STOMP_DAMAGE.into())]);
            let crush = b.mv("CRUSH_MOVE", crush_move, vec![Intent::SingleAttack(CRUSH_DAMAGE.into()), Intent::Buff]);
            b.follow(stamp, plow);
            b.follow(plow, plow);
            b.follow(stun, beast_cry);
            b.follow(beast_cry, stomp);
            b.follow(stomp, crush);
            b.follow(crush, beast_cry);
            b.initial(stamp);
        })
    }

    fn should_disappear_from_doom(&self) -> bool {
        false
    }
}

fn stamp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::PlowPower, me, Dec::from_i32(cx.asc(PLOW_AMOUNT)), Some(me), None)?;
    Ok(())
}

fn plow_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(PLOW_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(PLOW_STRENGTH), Some(me), None)?;
    Ok(())
}

/// `StunnedMove`: clears `IsStunnedByPlowRemoval` (animation state only).
pub fn stunned_move(_cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    Ok(())
}

fn beast_cry_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::RingingPower, targets, Dec::ONE, Some(me), None)?;
    Ok(())
}

fn stomp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(STOMP_DAMAGE))
}

fn crush_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(CRUSH_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(CRUSH_STRENGTH)), Some(me), None)?;
    Ok(())
}
