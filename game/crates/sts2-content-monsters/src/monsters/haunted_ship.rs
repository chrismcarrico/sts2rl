// PORT-STATUS: done
//! `HauntedShip` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/HauntedShip.cs`
//
// Other overrides: HasPhobiaSpineSkin, MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class HauntedShip : MonsterModel
// {
//     private const string _attackTripleTrigger = "AttackTriple";
//     protected override bool HasPhobiaSpineSkin => true;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 67, 63);
//     public override int MaxInitialHp => MinInitialHp;
//     private int HauntDazed => 5;
//     private int SwipeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 13);
//     private int StompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     private int StompRepeat => 3;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.ArmorBig;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SWIPE_MOVE", SwipeMove, new SingleAttackIntent(SwipeDamage));
//         MoveState moveState2 = new MoveState("STOMP_MOVE", StompMove, new MultiAttackIntent(StompDamage, StompRepeat));
//         MoveState moveState3 = new MoveState("HAUNT_MOVE", HauntMove, new DebuffIntent(), new StatusIntent(HauntDazed))
//         {
//             FollowUpState = moveState
//         };
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState3);
//     }
//     private async Task SwipeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SwipeDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task StompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StompDamage).WithHitCount(StompRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackTriple", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task HauntMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0f);
//         await Cmd.Wait(0.6f);
//         VfxCmd.PlayOnCreatureCenter(Creature, "vfx/vfx_spooky_scream");
//         await Cmd.CustomScaledWait(0.2f, 0.5f);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 3m, Creature, null);
//         await CardPileCmd.AddToCombatAndPreview<Dazed>(targets, PileType.Discard, HauntDazed, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("attack_triple");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState3.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("AttackTriple", animState3);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

pub struct HauntedShip;

const HAUNT_DAZED: i32 = 5;
const SWIPE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 13);
const STOMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);
const STOMP_REPEAT: i32 = 3;

impl Hooks<CreatureId> for HauntedShip {}

impl MonsterBehavior for HauntedShip {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let swipe = b.mv("SWIPE_MOVE", swipe_move, vec![Intent::SingleAttack(SWIPE_DAMAGE.into())]);
            let stomp = b.mv("STOMP_MOVE", stomp_move, vec![Intent::MultiAttack(STOMP_DAMAGE.into(), STOMP_REPEAT.into())]);
            let haunt = b.mv("HAUNT_MOVE", haunt_move, vec![Intent::Debuff, Intent::Status(HAUNT_DAZED.into())]);
            b.follow(haunt, swipe);
            b.follow(swipe, stomp);
            b.follow(stomp, swipe);
            b.initial(haunt);
        })
    }
}

fn swipe_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SWIPE_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn stomp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(STOMP_DAMAGE))).with_hit_count(STOMP_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}

fn haunt_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, dec!(3), Some(me), None)?;
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Dazed, PileType::Discard, HAUNT_DAZED)?;
    Ok(())
}
