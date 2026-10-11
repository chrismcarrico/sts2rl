// PORT-STATUS: done
//! `CubexConstruct` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/CubexConstruct.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, SetupSkins, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class CubexConstruct : MonsterModel
// {
//     private static readonly string[] _eyeOptions = new string[3] { "diamondeye", "circleeye", "squareeye" };
//     private static readonly string[] _mossOptions = new string[3] { "moss1", "moss2", "moss3" };
//     private const string _chargeTrigger = "Charge";
//     private const string _attackEndTrigger = "AttackEnd";
//     private const string _chargeStartAnimId = "charge_start";
//     private const int _expelRepeats = 2;
//     private const string _burrowSfx = "event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_burrow";
//     private const string _chargedLoopSfx = "event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack";
//     private bool _isBurrowed;
//     private bool _isCharging;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 70, 65);
//     public override int MaxInitialHp => MinInitialHp;
//     private int BlastDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int ExpelDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     private bool IsBurrowed
//     {
//         get
//         {
//             return _isBurrowed;
//         }
//         set
//         {
//             AssertMutable();
//             _isBurrowed = value;
//         }
//     }
//     private bool IsCharging
//     {
//         get
//         {
//             return _isCharging;
//         }
//         set
//         {
//             AssertMutable();
//             _isCharging = value;
//         }
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkin megaSkin = spine.NewSkin("custom-skin");
//         MegaSkeletonDataResource data = skeleton.GetData();
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_eyeOptions)));
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_mossOptions)));
//         skeleton.SetSkin(megaSkin);
//         skeleton.SetSlotsToSetupPose();
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await CreatureCmd.GainBlock(Creature, 13m, ValueProp.Move, null);
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         Creature.CurrentHpChanged += OnHpChanged;
//         IsBurrowed = true;
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack");
//         Creature.CurrentHpChanged -= OnHpChanged;
//     }
//     private void OnHpChanged(int oldHp, int newHp)
//     {
//         if (newHp < oldHp)
//         {
//             SfxCmd.SetParam("event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack", "enemy_hurt", 1f);
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CHARGE_UP_MOVE", ChargeUpMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("REPEATER_BLAST_MOVE", RepeaterBlastMove, new SingleAttackIntent(BlastDamage), new BuffIntent());
//         MoveState moveState3 = new MoveState("REPEATER_BLAST_MOVE_2", RepeaterBlastMove, new SingleAttackIntent(BlastDamage), new BuffIntent());
//         MoveState moveState4 = new MoveState("EXPEL_MOVE", ExpelBlastMove, new MultiAttackIntent(ExpelDamage, 2));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ChargeUpMove(IReadOnlyList<Creature> targets)
//     {
//         IsBurrowed = false;
//         IsCharging = true;
//         SfxCmd.PlayLoop(Creature, "event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack", "loop", 2f);
//         await CreatureCmd.TriggerAnim(Creature, "Charge", 0f);
//         await Cmd.Wait(0.75f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     private async Task RepeaterBlastMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.SetParam("event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack", "loop", 1f);
//         await Cmd.Wait(0.4f);
//         await DamageCmd.Attack(BlastDamage).FromMonster(this).WithAttackerAnim("Attack", 0f)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(null);
//         SfxCmd.SetParam("event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack", "loop", 0f);
//         await Cmd.Wait(0.2f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//         await CreatureCmd.TriggerAnim(Creature, "AttackEnd", 0f);
//     }
//     private async Task ExpelBlastMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.SetParam("event:/sfx/enemy/enemy_attacks/cubex_construct/cubex_construct_charge_attack", "loop", 1f);
//         await Cmd.Wait(0.4f);
//         await DamageCmd.Attack(ExpelDamage).WithHitCount(2).FromMonster(this)
//             .WithAttackerAnim("Attack", 0f)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(null);
//         await Cmd.Wait(0.2f);
//         await CreatureCmd.TriggerAnim(Creature, "AttackEnd", 0f);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState nextState = new AnimState("burrowed_loop", isLooping: true)
//         {
//             BoundsContainer = "BurrowedBounds"
//         };
//         AnimState animState = new AnimState("burrow");
//         AnimState animState2 = new AnimState("unburrow");
//         AnimState nextState2 = new AnimState("idle_loop", isLooping: true)
//         {
//             BoundsContainer = "IdleBounds"
//         };
//         AnimState animState3 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState animState5 = new AnimState("charge_start")
//         {
//             BoundsContainer = "ChargingBounds"
//         };
//         AnimState nextState3 = new AnimState("charge_loop", isLooping: true);
//         AnimState state2 = new AnimState("attack_loop", isLooping: true);
//         AnimState animState6 = new AnimState("attack_finish");
//         animState.NextState = nextState;
//         animState2.NextState = animState5;
//         animState6.NextState = animState5;
//         animState3.NextState = nextState2;
//         animState5.NextState = nextState3;
//         animState4.NextState = nextState3;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Charge", animState2);
//         creatureAnimator.AddAnyState("Attack", state2);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("AttackEnd", animState6);
//         creatureAnimator.AddAnyState("Hit", animState3, () => !IsBurrowed && !IsCharging);
//         creatureAnimator.AddAnyState("Hit", animState4, () => !IsBurrowed && IsCharging);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::{attack, multi_attack};

pub struct CubexConstruct;

const BLAST_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const EXPEL_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
/// `_expelRepeats`
const EXPEL_REPEATS: i32 = 2;

// DROPPED: `_isBurrowed`, `_isCharging`: only read by the animator's "Hit" conditions.
// DROPPED: `OnHpChanged` / `BeforeRemovedFromRoom`: only drive a looping SFX.

impl Hooks<CreatureId> for CubexConstruct {}

impl MonsterBehavior for CubexConstruct {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let charge_up = b.mv("CHARGE_UP_MOVE", charge_up_move, vec![Intent::Buff]);
            let blast = b.mv("REPEATER_BLAST_MOVE", repeater_blast_move, vec![Intent::SingleAttack(BLAST_DAMAGE.into()), Intent::Buff]);
            let blast2 = b.mv("REPEATER_BLAST_MOVE_2", repeater_blast_move, vec![Intent::SingleAttack(BLAST_DAMAGE.into()), Intent::Buff]);
            let expel = b.mv("EXPEL_MOVE", expel_blast_move, vec![Intent::MultiAttack(EXPEL_DAMAGE.into(), EXPEL_REPEATS.into())]);
            b.follow(charge_up, blast);
            b.follow(blast, blast2);
            b.follow(blast2, expel);
            b.follow(expel, blast);
            b.initial(charge_up);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        CreatureCmd::gain_block(cx, me, Dec::from_i32(13), ValueProp::MOVE, None)?;
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, Dec::ONE, Some(me), None)?;
        Ok(())
    }
}

fn charge_up_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}

fn repeater_blast_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(BLAST_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}

fn expel_blast_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(EXPEL_DAMAGE), EXPEL_REPEATS)
}
