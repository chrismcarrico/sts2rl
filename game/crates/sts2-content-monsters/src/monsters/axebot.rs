// PORT-STATUS: done
//! `Axebot` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Axebot.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Axebot : MonsterModel
// {
//     private const int _oneTwoRepeat = 2;
//     private const string _hammerUppercutTrigger = "uppercut";
//     private const string _sharpenTrigger = "sharpen";
//     public const string respawnTrigger = "respawn";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/axebot/axebot_buff";
//     private const string _spinSfx = "event:/sfx/enemy/enemy_attacks/axebot/axebot_attack_spin";
//     private int? _stockOverrideAmount;
//     private bool _shouldPlaySpawnAnimation;
//     private int BootUpBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 10);
//     private int OneTwoDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 10, 9);
//     private int BootUpStrGain => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int HammerUppercutDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 12);
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 76, 70);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 86, 78);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public int StockAmount
//     {
//         get
//         {
//             return _stockOverrideAmount ?? 2;
//         }
//         set
//         {
//             AssertMutable();
//             _stockOverrideAmount = value;
//         }
//     }
//     public bool ShouldPlaySpawnAnimation
//     {
//         get
//         {
//             return _shouldPlaySpawnAnimation;
//         }
//         set
//         {
//             AssertMutable();
//             _shouldPlaySpawnAnimation = value;
//         }
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         if (StockAmount > 0)
//         {
//             await PowerCmd.Apply<StockPower>(new ThrowingPlayerChoiceContext(), Creature, StockAmount, null, null);
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BOOT_UP_MOVE", BootUpMove, new DefendIntent(), new BuffIntent());
//         MoveState moveState2 = new MoveState("ONE_TWO_MOVE", OneTwoMove, new MultiAttackIntent(OneTwoDamage, 2));
//         MoveState moveState3 = (MoveState)(moveState.FollowUpState = new MoveState("HAMMER_UPPERCUT_MOVE", HammerUppercutMove, new SingleAttackIntent(HammerUppercutDamage), new DebuffIntent()));
//         moveState3.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         if (_stockOverrideAmount.HasValue)
//         {
//             return new MonsterMoveStateMachine(list, moveState);
//         }
//         return new MonsterMoveStateMachine(list, moveState3);
//     }
//     private async Task BootUpMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/axebot/axebot_buff");
//         await CreatureCmd.TriggerAnim(Creature, "sharpen", 0.3f);
//         await Cmd.Wait(0.25f);
//         await CreatureCmd.GainBlock(Creature, BootUpBlock, ValueProp.Move, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, BootUpStrGain * (2 - StockAmount), Creature, null);
//     }
//     private async Task OneTwoMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(OneTwoDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.35f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .OnlyPlayAnimOnce()
//             .Execute(null);
//     }
//     private async Task HammerUppercutMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HammerUppercutDamage).FromMonster(this).WithAttackerAnim("uppercut", 0.8f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/axebot/axebot_attack_spin")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack");
//         AnimState animState3 = new AnimState("special");
//         AnimState animState4 = new AnimState("sharpen");
//         AnimState animState5 = new AnimState("respawn");
//         AnimState animState6 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState6.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(_shouldPlaySpawnAnimation ? animState5 : animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState6);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("uppercut", animState3);
//         creatureAnimator.AddAnyState("sharpen", animState4);
//         creatureAnimator.AddAnyState("respawn", animState5);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct Axebot;

/// `_stockOverrideAmount.HasValue` (set by `StockPower` on the respawned Axebot).
pub const HAS_STOCK_OVERRIDE: usize = 0;
/// `_stockOverrideAmount` when it has a value.
pub const STOCK_OVERRIDE_AMOUNT: usize = 1;
// DROPPED: ShouldPlaySpawnAnimation / _shouldPlaySpawnAnimation: only picks the animator's first state.

const ONE_TWO_REPEAT: i32 = 2;
const BOOT_UP_BLOCK: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 10);
const ONE_TWO_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 10, 9);
const BOOT_UP_STR_GAIN: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const HAMMER_UPPERCUT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 12);

impl Hooks<CreatureId> for Axebot {}

/// `StockAmount`: `_stockOverrideAmount ?? 2`
fn stock_amount(g: &Game, me: CreatureId) -> i32 {
    let m = g.monster(me);
    if m.state[HAS_STOCK_OVERRIDE] != 0 {
        m.state[STOCK_OVERRIDE_AMOUNT]
    } else {
        2
    }
}

fn build(b: &mut GraphBuilder, has_override: bool) {
    let boot_up = b.mv("BOOT_UP_MOVE", boot_up_move, vec![Intent::Defend, Intent::Buff]);
    let one_two = b.mv("ONE_TWO_MOVE", one_two_move, vec![Intent::MultiAttack(ONE_TWO_DAMAGE.into(), ONE_TWO_REPEAT.into())]);
    let uppercut = b.mv("HAMMER_UPPERCUT_MOVE", hammer_uppercut_move, vec![Intent::SingleAttack(HAMMER_UPPERCUT_DAMAGE.into()), Intent::Debuff]);
    b.follow(boot_up, uppercut);
    b.follow(uppercut, one_two);
    b.follow(one_two, uppercut);
    if has_override {
        b.initial(boot_up);
    } else {
        b.initial(uppercut);
    }
}

impl MonsterBehavior for Axebot {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        if g.monster(me).state[HAS_STOCK_OVERRIDE] != 0 {
            graph!(|b| { build(b, true) })
        } else {
            graph!(|b| { build(b, false) })
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        let stock = stock_amount(cx.g, me);
        if stock > 0 {
            PowerCmd::apply(cx, PowerId::StockPower, me, Dec::from_i32(stock), None, None)?;
        }
        Ok(())
    }
}

fn boot_up_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(BOOT_UP_BLOCK)), ValueProp::MOVE, None)?;
    let strength = cx.asc(BOOT_UP_STR_GAIN) * (2 - stock_amount(cx.g, me));
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(strength), Some(me), None)?;
    Ok(())
}

fn one_two_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(ONE_TWO_DAMAGE), ONE_TWO_REPEAT)
}

fn hammer_uppercut_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(HAMMER_UPPERCUT_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, Dec::from_i32(2), Some(me), None)?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}
