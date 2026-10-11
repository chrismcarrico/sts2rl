// PORT-STATUS: done
//! `SpectralKnight` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SpectralKnight.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SpectralKnight : MonsterModel
// {
//     private const int _soulFlameRepeat = 3;
//     private const string _attackFlameTrigger = "AttackFlame";
//     private const string _attackSwordTrigger = "AttackSword";
//     private const string _hexSfx = "event:/sfx/enemy/enemy_attacks/spectral_knight/spectral_knight_hex";
//     private const string _soulFlameSfx = "event:/sfx/enemy/enemy_attacks/spectral_knight/spectral_knight_soul_flame";
//     private const string _soulSlashSfx = "event:/sfx/enemy/enemy_attacks/spectral_knight/spectral_knight_soul_slash";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 97, 93);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     private int SoulSlashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 15);
//     private int SoulFlameDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("HEX", HexMove, new DebuffIntent());
//         MoveState moveState2 = new MoveState("SOUL_SLASH", SoulSlashMove, new SingleAttackIntent(SoulSlashDamage));
//         MoveState moveState3 = new MoveState("SOUL_FLAME", SoulFlameMove, new MultiAttackIntent(SoulFlameDamage, 3));
//         RandomBranchState randomBranchState = new RandomBranchState("RAND");
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = randomBranchState;
//         moveState3.FollowUpState = randomBranchState;
//         randomBranchState.AddBranch(moveState2, 2);
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CannotRepeat);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task HexMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.3f);
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/spectral_knight/spectral_knight_hex");
//         foreach (Creature target in targets)
//         {
//             await PowerCmd.Apply<HexPower>(new ThrowingPlayerChoiceContext(), target, 2m, Creature, null);
//         }
//     }
//     private async Task SoulSlashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SoulSlashDamage).FromMonster(this).WithAttackerAnim("AttackSword", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/spectral_knight/spectral_knight_soul_slash")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task SoulFlameMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SoulFlameDamage).WithHitCount(3).FromMonster(this)
//             .OnlyPlayAnimOnce()
//             .WithAttackerAnim("AttackFlame", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/spectral_knight/spectral_knight_soul_flame")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("attack_sword");
//         AnimState animState4 = new AnimState("attack_flame");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("AttackSword", animState3);
//         creatureAnimator.AddAnyState("AttackFlame", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct SpectralKnight;

const SOUL_FLAME_REPEAT: i32 = 3;
const SOUL_SLASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 15);
const SOUL_FLAME_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);

impl Hooks<CreatureId> for SpectralKnight {}

impl MonsterBehavior for SpectralKnight {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let hex = b.mv("HEX", hex_move, vec![Intent::Debuff]);
            let soul_slash = b.mv("SOUL_SLASH", soul_slash_move, vec![Intent::SingleAttack(SOUL_SLASH_DAMAGE.into())]);
            let soul_flame = b.mv("SOUL_FLAME", soul_flame_move, vec![Intent::MultiAttack(SOUL_FLAME_DAMAGE.into(), SOUL_FLAME_REPEAT.into())]);
            let rand = b.random("RAND");
            b.follow(hex, soul_slash);
            b.follow(soul_slash, rand);
            b.follow(soul_flame, rand);
            // AddBranch(state, maxRepeats: 2); AddBranch(state, MoveRepeatType.CannotRepeat)
            b.branch_times(rand, soul_slash, 2, 1.0);
            b.branch(rand, soul_flame, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(hex);
        })
    }
}

fn hex_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    for &target in targets {
        PowerCmd::apply(cx, PowerId::HexPower, target, Dec::from_i32(2), Some(me), None)?;
    }
    Ok(())
}

fn soul_slash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SOUL_SLASH_DAMAGE))
}

fn soul_flame_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SOUL_FLAME_DAMAGE), SOUL_FLAME_REPEAT)
}
