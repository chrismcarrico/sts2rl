// PORT-STATUS: done
//! `SoulNexus` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SoulNexus.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, ShouldFadeAfterDeath, TakeDamageSfxType, SetupSkins, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SoulNexus : MonsterModel
// {
//     private const string _maelstromMove = "MAELSTROM_MOVE";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 254, 234);
//     public override int MaxInitialHp => MinInitialHp;
//     private int SoulBurnDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 31, 29);
//     private int MaelstromDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private int MaelstromRepeat => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 4);
//     private int DrainLifeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 18);
//     public override bool ShouldFadeAfterDeath => false;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         spine.GetAnimationState().SetAnimation("tracks/writhe", loop: true, 1);
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         Creature.Died += AfterDeath;
//     }
//     private void AfterDeath(Creature _)
//     {
//         Creature.Died -= AfterDeath;
//         NCombatRoom.Instance.GetCreatureNode(Creature)?.SpineAnimation.SetAnimation("tracks/empty", loop: true, 1);
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         if (!CombatState.RunState.IsGameOver)
//         {
//             NCombatRoom.Instance?.GetCreatureNode(Creature)?.SpineAnimation.SetAnimation("tracks/empty", loop: true, 1);
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SOUL_BURN_MOVE", SoulBurnMove, new SingleAttackIntent(SoulBurnDamage));
//         MoveState moveState2 = new MoveState("MAELSTROM_MOVE", MaelstromMove, new MultiAttackIntent(MaelstromDamage, MaelstromRepeat));
//         MoveState moveState3 = new MoveState("DRAIN_LIFE_MOVE", DrainLifeMove, new SingleAttackIntent(DrainLifeDamage), new DebuffIntent(strong: true));
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND"))));
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat, 1f);
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat, 1f);
//         randomBranchState.AddBranch(moveState3, MoveRepeatType.CannotRepeat, 1f);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(randomBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task SoulBurnMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SoulBurnDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task MaelstromMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(MaelstromDamage).WithHitCount(MaelstromRepeat).FromMonster(this)
//             .OnlyPlayAnimOnce()
//             .WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task DrainLifeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(DrainLifeDamage).FromMonster(this).WithAttackerAnim("Cast", 1f)
//             .WithAttackerFx(null, CastSfx)
//             .Execute(null);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "MAELSTROM_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct SoulNexus;

const SOUL_BURN_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 31, 29);
const MAELSTROM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const MAELSTROM_REPEAT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 4);
const DRAIN_LIFE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 18);

impl Hooks<CreatureId> for SoulNexus {}

impl MonsterBehavior for SoulNexus {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let soul_burn = b.mv("SOUL_BURN_MOVE", soul_burn_move, vec![Intent::SingleAttack(SOUL_BURN_DAMAGE.into())]);
            let maelstrom = b.mv("MAELSTROM_MOVE", maelstrom_move, vec![Intent::MultiAttack(MAELSTROM_DAMAGE.into(), MAELSTROM_REPEAT.into())]);
            // DebuffIntent(strong: true)
            let drain_life = b.mv("DRAIN_LIFE_MOVE", drain_life_move, vec![Intent::SingleAttack(DRAIN_LIFE_DAMAGE.into()), Intent::Debuff]);
            let rand = b.random("RAND");
            b.follow(drain_life, rand);
            b.follow(maelstrom, rand);
            b.follow(soul_burn, rand);
            b.branch(rand, soul_burn, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, maelstrom, MoveRepeatType::CannotRepeat, 1.0);
            b.branch(rand, drain_life, MoveRepeatType::CannotRepeat, 1.0);
            b.initial(soul_burn);
        })
    }
    // DROPPED: AfterAddedToRoom / AfterDeath (Creature.Died handler) / BeforeRemovedFromRoom: animation track only.
}

fn soul_burn_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SOUL_BURN_DAMAGE))
}

fn maelstrom_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(MAELSTROM_DAMAGE), cx.asc(MAELSTROM_REPEAT))
}

fn drain_life_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(DRAIN_LIFE_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, Dec::from_i32(2), Some(me), None)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}
