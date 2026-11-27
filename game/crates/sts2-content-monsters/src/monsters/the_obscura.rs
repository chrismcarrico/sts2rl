// PORT-STATUS: done
//! `TheObscura` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TheObscura.cs`
//
// Other overrides: HasPhobiaSpineSkin, AttackSfx, DeathSfx, MinInitialHp, MaxInitialHp, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TheObscura : MonsterModel
// {
//     private const string _summonTrigger = "Summon";
//     private const string _piercingGazeMove = "PIERCING_GAZE_MOVE";
//     private const string _summonSfx = "event:/sfx/enemy/enemy_attacks/obscura/obscura_summon";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/obscura/obscura_buff";
//     private bool _hasSummoned;
//     protected override bool HasPhobiaSpineSkin => true;
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/obscura/obscura_attack";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/obscura/obscura_die";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 129, 123);
//     public override int MaxInitialHp => MinInitialHp;
//     private int PiercingGazeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     private int HardeningStrikeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private int HardeningStrikeBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private bool HasSummoned
//     {
//         get
//         {
//             return _hasSummoned;
//         }
//         set
//         {
//             AssertMutable();
//             _hasSummoned = value;
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("ILLUSION_MOVE", IllusionMove, new SummonIntent());
//         MoveState moveState2 = new MoveState("PIERCING_GAZE_MOVE", PiercingGazeMove, new SingleAttackIntent(PiercingGazeDamage));
//         MoveState moveState3 = new MoveState("SAIL_MOVE", WailMove, new BuffIntent());
//         MoveState moveState4 = new MoveState("HARDENING_STRIKE_MOVE", HardeningStrikeMove, new SingleAttackIntent(HardeningStrikeDamage), new DefendIntent());
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState4.FollowUpState = (moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND")))));
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState4, MoveRepeatType.CannotRepeat);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task IllusionMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/obscura/obscura_summon");
//         await CreatureCmd.TriggerAnim(Creature, "Summon", 0.15f);
//         if (CombatState.IsLiveCombat())
//         {
//             await CreatureCmd.Add<Parafright>(CombatState, "illusion");
//         }
//         HasSummoned = true;
//     }
//     private async Task PiercingGazeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PiercingGazeDamage).FromMonster(this).WithAttackerFx(null, AttackSfx)
//             .WithAttackerAnim("Attack", 0.3f)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task WailMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/obscura/obscura_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.7f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature.CombatState.GetTeammatesOf(Creature), 3m, Creature, null);
//     }
//     private async Task HardeningStrikeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HardeningStrikeDamage).FromMonster(this).WithAttackerFx(null, AttackSfx)
//             .WithAttackerAnim("Attack", 0.3f)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, HardeningStrikeBlock, ValueProp.Move, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState nextState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState = new AnimState("attack");
//         AnimState state = new AnimState("die");
//         AnimState animState2 = new AnimState("hurt");
//         AnimState animState3 = new AnimState("cast");
//         AnimState animState4 = new AnimState("cast_intro");
//         AnimState animState5 = new AnimState("hurt_intro");
//         AnimState state2 = new AnimState("die_intro");
//         AnimState animState6 = new AnimState("intro_loop", isLooping: true);
//         animState.NextState = nextState;
//         animState2.NextState = nextState;
//         animState3.NextState = nextState;
//         animState4.NextState = nextState;
//         animState5.NextState = animState6;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState6, controller);
//         creatureAnimator.AddAnyState("Attack", animState);
//         creatureAnimator.AddAnyState("Hit", animState2, () => HasSummoned);
//         creatureAnimator.AddAnyState("Hit", animState5, () => !HasSummoned);
//         creatureAnimator.AddAnyState("Dead", state, () => HasSummoned);
//         creatureAnimator.AddAnyState("Dead", state2, () => !HasSummoned);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Summon", animState4);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "PIERCING_GAZE_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct TheObscura;

/// `_hasSummoned` (written, never read by gameplay).
pub const HAS_SUMMONED: usize = 0;

const PIERCING_GAZE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);
const HARDENING_STRIKE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const HARDENING_STRIKE_BLOCK: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);

impl Hooks<CreatureId> for TheObscura {}

impl MonsterBehavior for TheObscura {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let illusion = b.mv("ILLUSION_MOVE", illusion_move, vec![Intent::Summon]);
            let gaze = b.mv("PIERCING_GAZE_MOVE", piercing_gaze_move, vec![Intent::SingleAttack(PIERCING_GAZE_DAMAGE.into())]);
            // The id really is "SAIL_MOVE" in the C#.
            let wail = b.mv("SAIL_MOVE", wail_move, vec![Intent::Buff]);
            let hardening = b.mv("HARDENING_STRIKE_MOVE", hardening_strike_move, vec![Intent::SingleAttack(HARDENING_STRIKE_DAMAGE.into()), Intent::Defend]);
            let rand = b.random("RAND");
            b.follow(illusion, rand);
            b.follow(gaze, rand);
            b.follow(wail, rand);
            b.follow(hardening, rand);
            b.branch(rand, gaze, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, wail, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, hardening, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(illusion);
        })
    }
}

fn illusion_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::add(cx, MonsterId::Parafright, Some("illusion"))?;
    cx.monster_mut(me).state[HAS_SUMMONED] = 1;
    Ok(())
}

fn piercing_gaze_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PIERCING_GAZE_DAMAGE), 1)
}

fn wail_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    // MP-OK: `GetTeammatesOf(Creature)` is the enemy side (the monster's teammates), not players.
    let teammates = cx.teammates_of(me);
    PowerCmd::apply_all(cx, PowerId::StrengthPower, &teammates, dec!(3), Some(me), None)?;
    Ok(())
}

fn hardening_strike_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(HARDENING_STRIKE_DAMAGE), 1)?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(HARDENING_STRIKE_BLOCK)), ValueProp::MOVE, None)?;
    Ok(())
}
