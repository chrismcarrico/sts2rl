// PORT-STATUS: done
//! `SpinyToad` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SpinyToad.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, AttackSfx, DeathSfx, TakeDamageSfxType, GenerateMoveStateMachine, AfterAddedToRoom, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SpinyToad : MonsterModel
// {
//     private const string _spikeTrigger = "Spiked";
//     private const string _unSpikeTrigger = "Unspiked";
//     private const string _attackHeavySfx = "event:/sfx/enemy/enemy_attacks/spiny_toad/spiny_toad_explode";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/spiny_toad/spiny_toad_protrude";
//     private bool _isSpiny;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 121, 116);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 124, 119);
//     private int LashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 17);
//     private int ExplosionDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 25, 23);
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/spiny_toad/spiny_toad_lick";
//     public bool IsSpiny
//     {
//         get
//         {
//             return _isSpiny;
//         }
//         set
//         {
//             AssertMutable();
//             _isSpiny = value;
//         }
//     }
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/spiny_toad/spiny_toad_die";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("PROTRUDING_SPIKES_MOVE", SpikesMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("SPIKE_EXPLOSION_MOVE", ExplosionMove, new SingleAttackIntent(ExplosionDamage));
//         MoveState moveState3 = new MoveState("TONGUE_LASH_MOVE", LashMove, new SingleAttackIntent(LashDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public override Task AfterAddedToRoom()
//     {
//         base.AfterAddedToRoom();
//         return Task.CompletedTask;
//     }
//     private async Task SpikesMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/spiny_toad/spiny_toad_protrude");
//         await CreatureCmd.TriggerAnim(Creature, "Spiked", 0.5f);
//         IsSpiny = true;
//         await PowerCmd.Apply<ThornsPower>(new ThrowingPlayerChoiceContext(), Creature, 5m, Creature, null);
//     }
//     private async Task ExplosionMove(IReadOnlyList<Creature> targets)
//     {
//         IsSpiny = false;
//         await DamageCmd.Attack(ExplosionDamage).FromMonster(this).WithAttackerAnim("Unspiked", 0.7f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/spiny_toad/spiny_toad_explode")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<ThornsPower>(new ThrowingPlayerChoiceContext(), Creature, -5m, Creature, null);
//         await Cmd.Wait(1f);
//     }
//     private async Task LashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(LashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState3 = new AnimState("protrude");
//         AnimState animState4 = new AnimState("lick");
//         AnimState animState5 = new AnimState("explode");
//         AnimState animState6 = new AnimState("idle_naked_loop", isLooping: true);
//         AnimState animState7 = new AnimState("hurt_naked");
//         AnimState state2 = new AnimState("die_naked");
//         animState6.AddBranch("Spiked", animState3);
//         animState.AddBranch("Unspiked", animState5);
//         animState3.NextState = animState;
//         animState7.NextState = animState6;
//         animState7.AddBranch("Spiked", animState3);
//         animState2.NextState = animState;
//         animState2.AddBranch("Unspiked", animState5);
//         animState4.NextState = animState6;
//         animState5.NextState = animState6;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState6, controller);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Hit", animState7, () => !IsSpiny);
//         creatureAnimator.AddAnyState("Hit", animState2, () => IsSpiny);
//         creatureAnimator.AddAnyState("Dead", state2, () => !IsSpiny);
//         creatureAnimator.AddAnyState("Dead", state, () => IsSpiny);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct SpinyToad;

/// `_isSpiny` (only read by the animator; kept because it is cheap).
pub const IS_SPINY: usize = 0;

const LASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 17);
const EXPLOSION_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 25, 23);

impl Hooks<CreatureId> for SpinyToad {}

impl MonsterBehavior for SpinyToad {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let spikes = b.mv("PROTRUDING_SPIKES_MOVE", spikes_move, vec![Intent::Buff]);
            let explosion = b.mv("SPIKE_EXPLOSION_MOVE", explosion_move, vec![Intent::SingleAttack(EXPLOSION_DAMAGE.into())]);
            let lash = b.mv("TONGUE_LASH_MOVE", lash_move, vec![Intent::SingleAttack(LASH_DAMAGE.into())]);
            b.follow(spikes, explosion);
            b.follow(explosion, lash);
            b.follow(lash, spikes);
            b.initial(spikes);
        })
    }
}

fn spikes_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_SPINY] = 1;
    PowerCmd::apply(cx, PowerId::ThornsPower, me, dec!(5), Some(me), None)?;
    Ok(())
}

fn explosion_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_SPINY] = 0;
    multi_attack(cx, me, cx.asc(EXPLOSION_DAMAGE), 1)?;
    PowerCmd::apply(cx, PowerId::ThornsPower, me, dec!(-5), Some(me), None)?;
    Ok(())
}

fn lash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(LASH_DAMAGE), 1)
}
