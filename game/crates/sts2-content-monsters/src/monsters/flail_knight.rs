// PORT-STATUS: done
//! `FlailKnight` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/FlailKnight.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public class FlailKnight : MonsterModel
// {
//     private const string _flailAttackTrigger = "FlailAttack";
//     private const string _ramAttackTrigger = "RamAttack";
//     private const string _flailSfx = "event:/sfx/enemy/enemy_attacks/flail_knight/flail_knight_flail";
//     private const string _chantSfx = "event:/sfx/enemy/enemy_attacks/flail_knight/flail_knight_war_chant";
//     private const string _ramSfx = "event:/sfx/enemy/enemy_attacks/flail_knight/flail_knight_ram";
//     private const int _flailRepeat = 2;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 108, 101);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     private int FlailDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 10, 9);
//     private int RamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 15);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("WAR_CHANT", WarChantMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("FLAIL_MOVE", FlailMove, new MultiAttackIntent(FlailDamage, 2));
//         MoveState moveState3 = new MoveState("RAM_MOVE", RamMove, new SingleAttackIntent(RamDamage));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat);
//         randomBranchState.AddBranch(moveState2, 2);
//         randomBranchState.AddBranch(moveState3, 2);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState3);
//     }
//     private async Task WarChantMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/flail_knight/flail_knight_war_chant");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     public async Task FlailMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(FlailDamage).WithHitCount(2).FromMonster(this)
//             .OnlyPlayAnimOnce()
//             .WithAttackerAnim("FlailAttack", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/flail_knight/flail_knight_flail")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task RamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(RamDamage).FromMonster(this).WithAttackerAnim("RamAttack", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/flail_knight/flail_knight_ram")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack_flail");
//         AnimState animState4 = new AnimState("attack_ram");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("FlailAttack", animState3);
//         creatureAnimator.AddAnyState("RamAttack", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct FlailKnight;

const FLAIL_REPEAT: i32 = 2;
const FLAIL_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 10, 9);
const RAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 15);

impl Hooks<CreatureId> for FlailKnight {}

impl MonsterBehavior for FlailKnight {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let war_chant = b.mv("WAR_CHANT", war_chant_move, vec![Intent::Buff]);
            let flail = b.mv("FLAIL_MOVE", flail_move, vec![Intent::MultiAttack(FLAIL_DAMAGE.into(), FLAIL_REPEAT.into())]);
            let ram = b.mv("RAM_MOVE", ram_move, vec![Intent::SingleAttack(RAM_DAMAGE.into())]);
            let rand = b.random("RAND");
            b.follow(ram, rand);
            b.follow(flail, rand);
            b.follow(war_chant, rand);
            // AddBranch(state, MoveRepeatType.CannotRepeat); AddBranch(state, maxRepeats: 2)
            b.branch(rand, war_chant, MoveRepeatType::CannotRepeat, 1.0);
            b.branch_times(rand, flail, 2, 1.0);
            b.branch_times(rand, ram, 2, 1.0);
            b.initial(ram);
        })
    }
}

fn war_chant_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(3), Some(me), None)?;
    Ok(())
}

pub fn flail_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(FLAIL_DAMAGE), FLAIL_REPEAT)
}

fn ram_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(RAM_DAMAGE))
}
