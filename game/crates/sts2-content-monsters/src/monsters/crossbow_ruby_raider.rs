// PORT-STATUS: done
//! `CrossbowRubyRaider` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/CrossbowRubyRaider.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class CrossbowRubyRaider : MonsterModel
// {
//     private const string _reloadTrigger = "Reload";
//     private const string _reloadSfx = "event:/sfx/enemy/enemy_attacks/crossbow_ruby_raider/crossbow_ruby_raider_reload";
//     private bool _isCrossbowReloaded;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 22, 21);
//     private int FireDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     private bool IsCrossbowReloaded
//     {
//         get
//         {
//             return _isCrossbowReloaded;
//         }
//         set
//         {
//             AssertMutable();
//             _isCrossbowReloaded = value;
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("FIRE_MOVE", FireMove, new SingleAttackIntent(FireDamage));
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("RELOAD_MOVE", ReloadMove, new DefendIntent()));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState2);
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task FireMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(FireDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         IsCrossbowReloaded = false;
//     }
//     private async Task ReloadMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/crossbow_ruby_raider/crossbow_ruby_raider_reload");
//         await CreatureCmd.TriggerAnim(Creature, "Reload", 0.25f);
//         await CreatureCmd.GainBlock(Creature, 3m, ValueProp.Move, null);
//         IsCrossbowReloaded = true;
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState nextState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState2 = new AnimState("attack");
//         AnimState animState3 = new AnimState("hurt_empty");
//         AnimState animState4 = new AnimState("idle_loop_empty", isLooping: true);
//         AnimState animState5 = new AnimState("hurt_empty");
//         AnimState state2 = new AnimState("die_empty");
//         AnimState animState6 = new AnimState("reload");
//         animState.NextState = nextState;
//         animState2.NextState = animState4;
//         animState3.NextState = animState4;
//         animState5.NextState = animState4;
//         animState6.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState4, controller);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("Reload", animState6);
//         creatureAnimator.AddAnyState("Hit", animState5, () => !IsCrossbowReloaded);
//         creatureAnimator.AddAnyState("Hit", animState, () => IsCrossbowReloaded);
//         creatureAnimator.AddAnyState("Dead", state2, () => !IsCrossbowReloaded);
//         creatureAnimator.AddAnyState("Dead", state, () => IsCrossbowReloaded);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct CrossbowRubyRaider;

const FIRE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);

// DROPPED: `_isCrossbowReloaded`: written by both moves, read only by the animator.

impl Hooks<CreatureId> for CrossbowRubyRaider {}

impl MonsterBehavior for CrossbowRubyRaider {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let fire = b.mv("FIRE_MOVE", fire_move, vec![Intent::SingleAttack(FIRE_DAMAGE.into())]);
            let reload = b.mv("RELOAD_MOVE", reload_move, vec![Intent::Defend]);
            b.follow(fire, reload);
            b.follow(reload, fire);
            b.initial(reload);
        })
    }
}

fn fire_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(FIRE_DAMAGE))
}

fn reload_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::gain_block(cx, me, Dec::from_i32(3), ValueProp::MOVE, None)?;
    Ok(())
}
