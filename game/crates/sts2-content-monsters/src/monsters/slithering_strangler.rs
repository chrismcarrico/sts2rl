// PORT-STATUS: done
//! `SlitheringStrangler` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SlitheringStrangler.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SlitheringStrangler : MonsterModel
// {
//     private const string _attackDefendTrigger = "AttackDefendTrigger";
//     private const string _attackHeadbuttSfx = "event:/sfx/enemy/enemy_attacks/slithering_strangler/slithering_strangler_attack_headbutt";
//     private const string _attackTailSfx = "event:/sfx/enemy/enemy_attacks/slithering_strangler/slithering_strangler_tail";
//     private const string _castSfx = "event:/sfx/enemy/enemy_attacks/slithering_strangler/slithering_strangler_cast";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 54, 53);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 56, 55);
//     private int ThwackDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int LashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 12);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Plant;
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CONSTRICT", ConstrictMove, new DebuffIntent());
//         MoveState moveState2 = new MoveState("THWACK", ThwackMove, new SingleAttackIntent(ThwackDamage), new DefendIntent());
//         MoveState moveState3 = new MoveState("LASH", LashMove, new SingleAttackIntent(LashDamage));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState.FollowUpState = new RandomBranchState("rand"));
//         moveState2.FollowUpState = moveState;
//         moveState3.FollowUpState = moveState;
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CanRepeatForever);
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CanRepeatForever);
//         list.Add(randomBranchState);
//         list.Add(moveState2);
//         list.Add(moveState);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ConstrictMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/slithering_strangler/slithering_strangler_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         await PowerCmd.Apply<ConstrictPower>(new ThrowingPlayerChoiceContext(), targets, 3m, Creature, null);
//     }
//     private async Task ThwackMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ThwackDamage).FromMonster(this).WithAttackerAnim("AttackDefendTrigger", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/slithering_strangler/slithering_strangler_attack_headbutt")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, 5m, ValueProp.Move, null);
//     }
//     private async Task LashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(LashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/slithering_strangler/slithering_strangler_tail")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("constrict");
//         AnimState animState3 = new AnimState("attack_defend");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState3.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("AttackDefendTrigger", animState5);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_overgrowth::attack;

pub struct SlitheringStrangler;

const THWACK_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const LASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 12);

impl Hooks<CreatureId> for SlitheringStrangler {}

impl MonsterBehavior for SlitheringStrangler {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let constrict = b.mv("CONSTRICT", constrict_move, vec![Intent::Debuff]);
            let thwack = b.mv("THWACK", thwack_move, vec![Intent::SingleAttack(THWACK_DAMAGE.into()), Intent::Defend]);
            let lash = b.mv("LASH", lash_move, vec![Intent::SingleAttack(LASH_DAMAGE.into())]);
            let rand = b.random("rand");
            b.follow(constrict, rand);
            b.follow(thwack, constrict);
            b.follow(lash, constrict);
            b.branch(rand, thwack, MoveRepeatType::CanRepeatForever, 1.0);
            b.branch(rand, lash, MoveRepeatType::CanRepeatForever, 1.0);
            b.initial(constrict);
        })
    }
}

fn constrict_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::ConstrictPower, targets, Dec::from_i32(3), Some(me), None)?;
    Ok(())
}

fn thwack_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(THWACK_DAMAGE))?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(5), ValueProp::MOVE, None)?;
    Ok(())
}

fn lash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(LASH_DAMAGE))
}
