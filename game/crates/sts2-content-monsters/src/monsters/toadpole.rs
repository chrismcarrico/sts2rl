// PORT-STATUS: done
//! `Toadpole` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Toadpole.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, SetupSkins, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Toadpole : MonsterModel
// {
//     private static readonly string[] _eyeOptions = new string[2] { "eye1", "eye2" };
//     private static readonly string[] _patternOptions = new string[2] { "pattern1", "pattern2" };
//     private bool _isFront;
//     private const string _attackSingleTrigger = "AttackSingle";
//     private const string _attackTripleTrigger = "AttackTriple";
//     private const string _spinAttackSfx = "event:/sfx/enemy/enemy_attacks/toadpole/toadpole_attack_spin";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 22, 21);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 26, 25);
//     public bool IsFront
//     {
//         get
//         {
//             return _isFront;
//         }
//         set
//         {
//             AssertMutable();
//             _isFront = value;
//         }
//     }
//     private int SpikeSpitDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int SpikeSpitRepeat => 3;
//     private int WhirlDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int SpikenAmount => 2;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkin megaSkin = spine.NewSkin("custom-skin");
//         MegaSkeletonDataResource data = skeleton.GetData();
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_eyeOptions)));
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_patternOptions)));
//         skeleton.SetSkin(megaSkin);
//         skeleton.SetSlotsToSetupPose();
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SPIKE_SPIT_MOVE", SpikeSpitMove, new MultiAttackIntent(SpikeSpitDamage, SpikeSpitRepeat));
//         MoveState moveState2 = new MoveState("WHIRL_MOVE", WhirlMove, new SingleAttackIntent(WhirlDamage));
//         MoveState moveState3 = new MoveState("SPIKEN_MOVE", SpikenMove, new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("INIT_MOVE");
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         moveState.FollowUpState = moveState2;
//         conditionalBranchState.AddState(moveState2, () => !((Toadpole)Creature.Monster).IsFront);
//         conditionalBranchState.AddState(moveState3, () => ((Toadpole)Creature.Monster).IsFront);
//         list.Add(conditionalBranchState);
//         list.Add(moveState3);
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, conditionalBranchState);
//     }
//     private async Task SpikeSpitMove(IReadOnlyList<Creature> targets)
//     {
//         await PowerCmd.Apply<ThornsPower>(new ThrowingPlayerChoiceContext(), Creature, -SpikenAmount, Creature, null);
//         await DamageCmd.Attack(SpikeSpitDamage).WithHitCount(SpikeSpitRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackTriple", 0.3f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/toadpole/toadpole_attack_spin")
//             .WithHitFx("vfx/vfx_attack_blunt", AttackSfx)
//             .Execute(null);
//     }
//     private async Task WhirlMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(WhirlDamage).FromMonster(this).WithAttackerAnim("AttackSingle", 0.15f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt", AttackSfx)
//             .Execute(null);
//     }
//     private async Task SpikenMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.2f);
//         await PowerCmd.Apply<ThornsPower>(new ThrowingPlayerChoiceContext(), Creature, SpikenAmount, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack_single");
//         AnimState animState4 = new AnimState("attack_triple");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState nextState = new AnimState("idle_loop_buffed", isLooping: true);
//         AnimState animState6 = new AnimState("attack_single_buffed");
//         AnimState animState7 = new AnimState("attack_triple");
//         AnimState animState8 = new AnimState("hurt_buffed");
//         AnimState state2 = new AnimState("die_buffed");
//         animState2.NextState = nextState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = nextState;
//         animState7.NextState = animState;
//         animState8.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("AttackSingle", animState3, () => !Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("AttackTriple", animState4, () => !Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("Dead", state, () => !Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("Hit", animState5, () => !Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("AttackSingle", animState6, () => Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("AttackTriple", animState7, () => Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("Dead", state2, () => Creature.HasPower<ThornsPower>());
//         creatureAnimator.AddAnyState("Hit", animState8, () => Creature.HasPower<ThornsPower>());
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Toadpole;

/// `_isFront` (set by the encounter).
pub const IS_FRONT: usize = 0;

const SPIKE_SPIT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const SPIKE_SPIT_REPEAT: i32 = 3;
const WHIRL_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const SPIKEN_AMOUNT: i32 = 2;

impl Hooks<CreatureId> for Toadpole {}

fn is_front(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[IS_FRONT] != 0
}
fn is_not_front(g: &Game, me: CreatureId) -> bool {
    !is_front(g, me)
}

impl MonsterBehavior for Toadpole {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let spike_spit = b.mv("SPIKE_SPIT_MOVE", spike_spit_move, vec![Intent::MultiAttack(SPIKE_SPIT_DAMAGE.into(), SPIKE_SPIT_REPEAT.into())]);
            let whirl = b.mv("WHIRL_MOVE", whirl_move, vec![Intent::SingleAttack(WHIRL_DAMAGE.into())]);
            let spiken = b.mv("SPIKEN_MOVE", spiken_move, vec![Intent::Buff]);
            let init = b.conditional("INIT_MOVE");
            b.follow(whirl, spiken);
            b.follow(spiken, spike_spit);
            b.follow(spike_spit, whirl);
            b.cond(init, whirl, is_not_front);
            b.cond(init, spiken, is_front);
            b.initial(init);
        })
    }
}

fn spike_spit_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::ThornsPower, me, Dec::from_i32(-SPIKEN_AMOUNT), Some(me), None)?;
    DamageCmd::attack(Dec::from_i32(cx.asc(SPIKE_SPIT_DAMAGE))).with_hit_count(SPIKE_SPIT_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}

fn whirl_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(WHIRL_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn spiken_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::ThornsPower, me, Dec::from_i32(SPIKEN_AMOUNT), Some(me), None)?;
    Ok(())
}
