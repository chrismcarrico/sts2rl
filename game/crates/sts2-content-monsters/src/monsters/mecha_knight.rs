// PORT-STATUS: done
//! `MechaKnight` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/MechaKnight.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, HurtSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class MechaKnight : MonsterModel
// {
//     private const int _flamethrowerCardCount = 4;
//     private const int _windupBlock = 15;
//     private const string _windUpTrigger = "windUp";
//     private const string _flameAttackTrigger = "flamethrower";
//     private const string _chargeTrigger = "charge";
//     private bool _isWoundUp;
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_buff";
//     private const string _dashSfx = "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_dash";
//     private const string _flamethrowerSfx = "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_flamethrower";
//     private const string _heavyAttackSfx = "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_heavy_attack";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 320, 300);
//     public override int MaxInitialHp => MinInitialHp;
//     private static int ChargeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 30, 25);
//     private static int HeavyCleaveDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 40, 35);
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_die";
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_hurt";
//     private bool IsWoundUp
//     {
//         get
//         {
//             return _isWoundUp;
//         }
//         set
//         {
//             AssertMutable();
//             _isWoundUp = value;
//         }
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CHARGE_MOVE", ChargeMove, new SingleAttackIntent(ChargeDamage));
//         MoveState moveState2 = new MoveState("FLAMETHROWER_MOVE", FlamethrowerMove, new StatusIntent(4));
//         MoveState moveState3 = new MoveState("WINDUP_MOVE", WindupMove, new DefendIntent(), new BuffIntent());
//         MoveState moveState4 = new MoveState("HEAVY_CLEAVE_MOVE", HeavyCleaveMove, new SingleAttackIntent(HeavyCleaveDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState4);
//         list.Add(moveState3);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ChargeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ChargeDamage).FromMonster(this).WithAttackerAnim("charge", 0.25f)
//             .WithWaitBeforeHit(0.5f, 1f)
//             .WithHitVfxNode((Creature _) => NSpikeSplashVfx.Create(Creature, VfxColor.Gold))
//             .WithHitFx(null, "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_dash")
//             .WithHitVfxNode((Creature _) => NBigSlashImpactVfx.Create(VfxCmd.GetSideCenter(CombatSide.Player, CombatState).Value, 180f, new Color("#80dbff")))
//             .Execute(null);
//     }
//     private async Task HeavyCleaveMove(IReadOnlyList<Creature> targets)
//     {
//         IsWoundUp = false;
//         await DamageCmd.Attack(HeavyCleaveDamage).FromMonster(this).WithAttackerAnim("Attack", 0.4f)
//             .WithHitFx(null, "event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_heavy_attack")
//             .AfterAttackerAnim(() =>
//             {
//                 NCombatRoom.Instance?.RadialBlur(VfxPosition.Left);
//                 NGame.Instance?.DoHitStop(ShakeStrength.Strong, ShakeDuration.Normal);
//                 return Task.CompletedTask;
//             })
//             .WithHitVfxNode((Creature _) => NBigSlashVfx.Create(VfxCmd.GetSideCenter(CombatSide.Player, CombatState).Value, facingRight: false))
//             .WithHitVfxNode((Creature _) => NBigSlashImpactVfx.Create(VfxCmd.GetSideCenter(CombatSide.Player, CombatState).Value, 180f, new Color("#80dbff")))
//             .Execute(null);
//     }
//     private async Task WindupMove(IReadOnlyList<Creature> targets)
//     {
//         IsWoundUp = true;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_buff");
//         await CreatureCmd.TriggerAnim(Creature, "windUp", 0.5f);
//         await CreatureCmd.GainBlock(Creature, 15m, ValueProp.Move, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 5m, Creature, null);
//     }
//     private async Task FlamethrowerMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/mechaknight/mechaknight_flamethrower");
//         await CreatureCmd.TriggerAnim(Creature, "flamethrower", 1.5f);
//         await CardPileCmd.AddToCombatAndPreview<Burn>(targets, PileType.Hand, 4, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState3 = new AnimState("attack_flame");
//         AnimState animState4 = new AnimState("attack_cleave");
//         AnimState animState5 = new AnimState("charge");
//         AnimState animState6 = new AnimState("wind_up");
//         AnimState animState7 = new AnimState("idle_loop_wound", isLooping: true);
//         AnimState animState8 = new AnimState("hurt_wound");
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState3.NextState = animState;
//         animState2.NextState = animState;
//         animState6.NextState = animState7;
//         animState8.NextState = animState7;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("flamethrower", animState3);
//         creatureAnimator.AddAnyState("charge", animState5);
//         creatureAnimator.AddAnyState("windUp", animState6);
//         animState.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState3.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState2.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState4.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState6.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState7.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState8.AddBranch("Hit", animState2, () => !IsWoundUp);
//         animState.AddBranch("Hit", animState8, () => IsWoundUp);
//         animState3.AddBranch("Hit", animState8, () => IsWoundUp);
//         animState2.AddBranch("Hit", animState8, () => IsWoundUp);
//         animState4.AddBranch("Hit", animState8, () => IsWoundUp);
//         animState6.AddBranch("Hit", animState8, () => IsWoundUp);
//         animState7.AddBranch("Hit", animState8, () => IsWoundUp);
//         animState8.AddBranch("Hit", animState8, () => IsWoundUp);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::attack;

pub struct MechaKnight;

const FLAMETHROWER_CARD_COUNT: i32 = 4;
const WINDUP_BLOCK: i32 = 15;
const CHARGE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 30, 25);
const HEAVY_CLEAVE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 40, 35);
// DROPPED: IsWoundUp / _isWoundUp: only read by the animator.

impl Hooks<CreatureId> for MechaKnight {}

impl MonsterBehavior for MechaKnight {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let charge = b.mv("CHARGE_MOVE", charge_move, vec![Intent::SingleAttack(CHARGE_DAMAGE.into())]);
            let flamethrower = b.mv("FLAMETHROWER_MOVE", flamethrower_move, vec![Intent::Status(FLAMETHROWER_CARD_COUNT.into())]);
            let windup = b.mv("WINDUP_MOVE", windup_move, vec![Intent::Defend, Intent::Buff]);
            let heavy_cleave = b.mv("HEAVY_CLEAVE_MOVE", heavy_cleave_move, vec![Intent::SingleAttack(HEAVY_CLEAVE_DAMAGE.into())]);
            b.follow(charge, flamethrower);
            b.follow(flamethrower, windup);
            b.follow(windup, heavy_cleave);
            b.follow(heavy_cleave, flamethrower);
            b.initial(charge);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, Dec::from_i32(3), Some(me), None)?;
        Ok(())
    }
}

fn charge_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(CHARGE_DAMAGE))
}

fn heavy_cleave_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(HEAVY_CLEAVE_DAMAGE))
}

fn windup_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::gain_block(cx, me, Dec::from_i32(WINDUP_BLOCK), ValueProp::MOVE, None)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(5), Some(me), None)?;
    Ok(())
}

fn flamethrower_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Burn, PileType::Hand, FLAMETHROWER_CARD_COUNT)?;
    Ok(())
}
