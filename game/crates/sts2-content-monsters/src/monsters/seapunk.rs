// PORT-STATUS: done
//! `Seapunk` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Seapunk.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, HurtSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Seapunk : MonsterModel
// {
//     private const string _multiAttackTrigger = "MultiAttack";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/seapunk/seapunk_buff";
//     private const string _kickSfx = "event:/sfx/enemy/enemy_attacks/seapunk/seapunk_kick";
//     private const string _kickMultiSfx = "event:/sfx/enemy/enemy_attacks/seapunk/seapunk_kick_multi";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 47, 44);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 49, 46);
//     private int SeaKickDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 11);
//     private int SpinningKickDamage => 2;
//     private int SpinningKickRepeat => 4;
//     private int BubbleBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 8, 7);
//     private int BubbleStr => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 2, 1);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Fur;
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/seapunk/seapunk_hurt";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SEA_KICK_MOVE", SeaKickMove, new SingleAttackIntent(SeaKickDamage));
//         MoveState moveState2 = new MoveState("SPINNING_KICK_MOVE", SpinningKickMove, new MultiAttackIntent(SpinningKickDamage, SpinningKickRepeat));
//         MoveState moveState3 = new MoveState("BUBBLE_BURP_MOVE", BubbleBurpMove, new BuffIntent(), new DefendIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task SeaKickMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SeaKickDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/seapunk/seapunk_kick")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task SpinningKickMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SpinningKickDamage).WithHitCount(SpinningKickRepeat).FromMonster(this)
//             .WithAttackerAnim("MultiAttack", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/seapunk/seapunk_kick_multi")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task BubbleBurpMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/seapunk/seapunk_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.75f);
//         await CreatureCmd.GainBlock(Creature, BubbleBlock, ValueProp.Move, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, BubbleStr, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack_multi");
//         AnimState animState3 = new AnimState("cast");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState2.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("MultiAttack", animState2);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Seapunk;

const SEA_KICK_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 11);
const SPINNING_KICK_DAMAGE: i32 = 2;
const SPINNING_KICK_REPEAT: i32 = 4;
const BUBBLE_BLOCK: AscValue = AscValue::new(Ascension::ToughEnemies, 8, 7);
const BUBBLE_STR: AscValue = AscValue::new(Ascension::DeadlyEnemies, 2, 1);

impl Hooks<CreatureId> for Seapunk {}

impl MonsterBehavior for Seapunk {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let sea_kick = b.mv("SEA_KICK_MOVE", sea_kick_move, vec![Intent::SingleAttack(SEA_KICK_DAMAGE.into())]);
            let spinning_kick =
                b.mv("SPINNING_KICK_MOVE", spinning_kick_move, vec![Intent::MultiAttack(SPINNING_KICK_DAMAGE.into(), SPINNING_KICK_REPEAT.into())]);
            let bubble_burp = b.mv("BUBBLE_BURP_MOVE", bubble_burp_move, vec![Intent::Buff, Intent::Defend]);
            b.follow(sea_kick, spinning_kick);
            b.follow(spinning_kick, bubble_burp);
            b.follow(bubble_burp, sea_kick);
            b.initial(sea_kick);
        })
    }
}

fn sea_kick_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SEA_KICK_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn spinning_kick_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(SPINNING_KICK_DAMAGE)).with_hit_count(SPINNING_KICK_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}

fn bubble_burp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(BUBBLE_BLOCK)), ValueProp::MOVE, None)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(BUBBLE_STR)), Some(me), None)?;
    Ok(())
}
