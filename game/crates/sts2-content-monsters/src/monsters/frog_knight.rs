// PORT-STATUS: done
//! `FrogKnight` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/FrogKnight.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class FrogKnight : MonsterModel
// {
//     private const string _buffTrigger = "Buff";
//     private const string _lashTrigger = "Lash";
//     private const string _chargeTrigger = "charge";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/frog_knight/frog_knight_buff";
//     private const string _chargeSfx = "event:/sfx/enemy/enemy_attacks/frog_knight/frog_knight_charge";
//     private const string _tongueLashSfx = "event:/sfx/enemy/enemy_attacks/frog_knight/frog_knight_tongue_lash";
//     private bool _hasBeetleCharged;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 199, 191);
//     public override int MaxInitialHp => MinInitialHp;
//     private int StrikeDownEvilDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 23, 21);
//     private int TongueLashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 13);
//     private int BeetleChargeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 40, 35);
//     private int PlatingAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 15);
//     private bool HasBeetleCharged
//     {
//         get
//         {
//             return _hasBeetleCharged;
//         }
//         set
//         {
//             AssertMutable();
//             _hasBeetleCharged = value;
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<PlatingPower>(new ThrowingPlayerChoiceContext(), Creature, PlatingAmount, Creature, null);
//         HasBeetleCharged = false;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("FOR_THE_QUEEN", ForTheQueenMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("STRIKE_DOWN_EVIL", StrikeDownEvilMove, new SingleAttackIntent(StrikeDownEvilDamage));
//         MoveState moveState3 = new MoveState("TONGUE_LASH", TongueLashMove, new SingleAttackIntent(TongueLashDamage), new DebuffIntent());
//         MoveState moveState4 = new MoveState("BEETLE_CHARGE", BeetleChargeMove, new SingleAttackIntent(BeetleChargeDamage));
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("HALF_HEALTH");
//         conditionalBranchState.AddState(moveState3, () => HasBeetleCharged || Creature.CurrentHp >= Creature.MaxHp / 2);
//         conditionalBranchState.AddState(moveState4, () => !HasBeetleCharged && Creature.CurrentHp < Creature.MaxHp / 2);
//         moveState.FollowUpState = conditionalBranchState;
//         moveState2.FollowUpState = moveState;
//         moveState3.FollowUpState = moveState2;
//         moveState4.FollowUpState = moveState3;
//         list.Add(conditionalBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState3);
//     }
//     private async Task ForTheQueenMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/frog_knight/frog_knight_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Buff", 0.4f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 5m, Creature, null);
//     }
//     private async Task StrikeDownEvilMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StrikeDownEvilDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task TongueLashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(TongueLashDamage).FromMonster(this).WithAttackerAnim("Lash", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/frog_knight/frog_knight_tongue_lash")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     private async Task BeetleChargeMove(IReadOnlyList<Creature> targets)
//     {
//         HasBeetleCharged = true;
//         await DamageCmd.Attack(BeetleChargeDamage).FromMonster(this).WithAttackerAnim("charge", 0.6f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/frog_knight/frog_knight_charge")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await Cmd.Wait(1f);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_tongue");
//         AnimState animState5 = new AnimState("charge");
//         AnimState animState6 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Buff", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Lash", animState4);
//         creatureAnimator.AddAnyState("charge", animState5);
//         creatureAnimator.AddAnyState("Dead", state);
//         animState.AddBranch("Hit", animState6);
//         animState2.AddBranch("Hit", animState6);
//         animState3.AddBranch("Hit", animState6);
//         animState4.AddBranch("Hit", animState6);
//         animState6.AddBranch("Hit", animState6);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::attack;

pub struct FrogKnight;

/// `_hasBeetleCharged`
const HAS_BEETLE_CHARGED: usize = 0;

const STRIKE_DOWN_EVIL_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 23, 21);
const TONGUE_LASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 13);
const BEETLE_CHARGE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 40, 35);
const PLATING_AMOUNT: AscValue = AscValue::new(Ascension::ToughEnemies, 19, 15);

impl Hooks<CreatureId> for FrogKnight {}

fn has_beetle_charged(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[HAS_BEETLE_CHARGED] != 0
}
/// `HasBeetleCharged || Creature.CurrentHp >= Creature.MaxHp / 2`
fn to_tongue_lash(g: &Game, me: CreatureId) -> bool {
    has_beetle_charged(g, me) || g.creature(me).hp >= g.creature(me).max_hp / 2
}
/// `!HasBeetleCharged && Creature.CurrentHp < Creature.MaxHp / 2`
fn to_beetle_charge(g: &Game, me: CreatureId) -> bool {
    !has_beetle_charged(g, me) && g.creature(me).hp < g.creature(me).max_hp / 2
}

impl MonsterBehavior for FrogKnight {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let for_the_queen = b.mv("FOR_THE_QUEEN", for_the_queen_move, vec![Intent::Buff]);
            let strike_down_evil = b.mv("STRIKE_DOWN_EVIL", strike_down_evil_move, vec![Intent::SingleAttack(STRIKE_DOWN_EVIL_DAMAGE.into())]);
            let tongue_lash = b.mv("TONGUE_LASH", tongue_lash_move, vec![Intent::SingleAttack(TONGUE_LASH_DAMAGE.into()), Intent::Debuff]);
            let beetle_charge = b.mv("BEETLE_CHARGE", beetle_charge_move, vec![Intent::SingleAttack(BEETLE_CHARGE_DAMAGE.into())]);
            let half_health = b.conditional("HALF_HEALTH");
            b.cond(half_health, tongue_lash, to_tongue_lash);
            b.cond(half_health, beetle_charge, to_beetle_charge);
            b.follow(for_the_queen, half_health);
            b.follow(strike_down_evil, for_the_queen);
            b.follow(tongue_lash, strike_down_evil);
            b.follow(beetle_charge, tongue_lash);
            b.initial(tongue_lash);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::PlatingPower, me, Dec::from_i32(cx.asc(PLATING_AMOUNT)), Some(me), None)?;
        cx.monster_mut(me).state[HAS_BEETLE_CHARGED] = 0;
        Ok(())
    }
}

fn for_the_queen_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(5), Some(me), None)?;
    Ok(())
}

fn strike_down_evil_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(STRIKE_DOWN_EVIL_DAMAGE))
}

fn tongue_lash_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(TONGUE_LASH_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}

fn beetle_charge_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[HAS_BEETLE_CHARGED] = 1;
    attack(cx, me, cx.asc(BEETLE_CHARGE_DAMAGE))
}
