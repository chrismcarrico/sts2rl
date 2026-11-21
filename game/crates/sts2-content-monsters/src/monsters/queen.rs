// PORT-STATUS: done
//! `Queen` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Queen.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: AttackSfx, AssetPaths, MinInitialHp, MaxInitialHp, TakeDamageSfxType, SetupSkins, BeforeRemovedFromRoom, AfterAddedToRoom, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Queen : MonsterModel
// {
//     private const string _puppetStringsMove = "PUPPET_STRINGS_MOVE";
//     private const string _burnBrightForMeMove = "BURN_BRIGHT_FOR_ME_MOVE";
//     private const string _executionMove = "EXECUTION_MOVE";
//     private const string _enrageMove = "ENRAGE_MOVE";
//     private const string _queenTrackName = "queen_progress";
//     private const string _castSfx = "event:/sfx/enemy/enemy_attacks/queen/queen_cast";
//     private const int _offWithYourHeadRepeat = 5;
//     private bool _hasAmalgamDied;
//     private Creature? _amalgam;
//     private MoveState _burnBrightForMeState;
//     private MoveState _enragedState;
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/queen/queen_arms_attack";
//     public override IEnumerable<string> AssetPaths => base.AssetPaths.Concat(ModelDb.Monster<TorchHeadAmalgam>().AssetPaths);
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 419, 400);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     private int OffWithYourHeadDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int ExecutionDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 18, 15);
//     private bool HasAmalgamDied
//     {
//         get
//         {
//             return _hasAmalgamDied;
//         }
//         set
//         {
//             AssertMutable();
//             _hasAmalgamDied = value;
//         }
//     }
//     private Creature? Amalgam
//     {
//         get
//         {
//             return _amalgam;
//         }
//         set
//         {
//             AssertMutable();
//             _amalgam = value;
//         }
//     }
//     private MoveState BurnBrightForMeState
//     {
//         get
//         {
//             return _burnBrightForMeState;
//         }
//         set
//         {
//             AssertMutable();
//             _burnBrightForMeState = value;
//         }
//     }
//     private MoveState EnragedState
//     {
//         get
//         {
//             return _enragedState;
//         }
//         set
//         {
//             AssertMutable();
//             _enragedState = value;
//         }
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         spine.GetAnimationState().SetAnimation("tracks/writhe", loop: true, 1);
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         if (!CombatState.RunState.IsGameOver)
//         {
//             NCombatRoom.Instance?.GetCreatureNode(Creature)?.SpineAnimation.SetAnimation("tracks/empty", loop: true, 1);
//         }
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         Amalgam = CombatState.Enemies.First((Creature c) => c.Monster is TorchHeadAmalgam);
//         NRunMusicController.Instance?.UpdateMusicParameter("queen_progress", 1f);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("PUPPET_STRINGS_MOVE", PuppetStringsMove, new CardDebuffIntent());
//         MoveState moveState2 = new MoveState("YOU_ARE_MINE_MOVE", YoureMineMove, new DebuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("YOURE_MINE_NOW_BRANCH");
//         BurnBrightForMeState = new MoveState("BURN_BRIGHT_FOR_ME_MOVE", BurnBrightForMeMove, new BuffIntent(), new DefendIntent());
//         ConditionalBranchState conditionalBranchState2 = new ConditionalBranchState("BURN_BRIGHT_FOR_ME_BRANCH");
//         MoveState moveState3 = new MoveState("OFF_WITH_YOUR_HEAD_MOVE", OffWithYourHeadMove, new MultiAttackIntent(OffWithYourHeadDamage, 5));
//         MoveState moveState4 = new MoveState("EXECUTION_MOVE", ExecutionMove, new SingleAttackIntent(ExecutionDamage));
//         EnragedState = new MoveState("ENRAGE_MOVE", EnrageMove, new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = conditionalBranchState;
//         conditionalBranchState.AddState(BurnBrightForMeState, () => !HasAmalgamDied);
//         conditionalBranchState.AddState(moveState3, () => HasAmalgamDied);
//         BurnBrightForMeState.FollowUpState = conditionalBranchState2;
//         conditionalBranchState2.AddState(BurnBrightForMeState, () => !HasAmalgamDied);
//         conditionalBranchState2.AddState(moveState3, () => HasAmalgamDied);
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = EnragedState;
//         EnragedState.FollowUpState = moveState3;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(BurnBrightForMeState);
//         list.Add(conditionalBranchState2);
//         list.Add(conditionalBranchState);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(EnragedState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task PuppetStringsMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/queen/queen_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<ChainsOfBindingPower>(new ThrowingPlayerChoiceContext(), targets, 3m, Creature, null);
//     }
//     private async Task YoureMineMove(IReadOnlyList<Creature> targets)
//     {
//         LocString line = MonsterModel.L10NMonsterLookup("QUEEN.banter");
//         TalkCmd.Play(line, Creature, VfxColor.Purple);
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/queen/queen_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 99m, Creature, null);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 99m, Creature, null);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, 99m, Creature, null);
//     }
//     private async Task BurnBrightForMeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/queen/queen_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.8f);
//         int strengthAmount = AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 1, 1);
//         List<Creature> source = Creature.CombatState.GetTeammatesOf(Creature).ToList();
//         foreach (Creature item in source.Where((Creature teammate) => teammate != Creature))
//         {
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), item, strengthAmount, Creature, null);
//         }
//         await CreatureCmd.GainBlock(Creature, 20m, ValueProp.Move, null);
//     }
//     private async Task OffWithYourHeadMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(OffWithYourHeadDamage).WithHitCount(5).FromMonster(this)
//             .WithAttackerAnim("Attack", 0.6f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task ExecutionMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ExecutionDamage).FromMonster(this).WithAttackerAnim("Attack", 0.6f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task EnrageMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/queen/queen_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature.Monster is TorchHeadAmalgam && Creature.IsAlive)
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("queen_progress", 2f);
//             HasAmalgamDied = true;
//             Amalgam = null;
//             LocString line = MonsterModel.L10NMonsterLookup("QUEEN.amalgamDeathSpeakLine");
//             TalkCmd.Play(line, Creature, VfxColor.Purple);
//             if (NextMove == BurnBrightForMeState)
//             {
//                 SetMoveImmediate(EnragedState);
//             }
//         }
//         if (creature == Creature)
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("queen_progress", 5f);
//             Creature.GetCreatureNode()?.SpineAnimation.SetAnimation("tracks/empty", loop: true, 1);
//         }
//         return Task.CompletedTask;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         if (moveStateId != "PUPPET_STRINGS_MOVE" && moveStateId != "BURN_BRIGHT_FOR_ME_MOVE" && moveStateId != "ENRAGE_MOVE")
//         {
//             return moveStateId != "EXECUTION_MOVE";
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::{attack, multi_attack};

pub struct Queen;

/// `_hasAmalgamDied`
const HAS_AMALGAM_DIED: usize = 0;
// DROPPED: Amalgam / _amalgam: assigned but never read by gameplay code.

const BURN_BRIGHT_FOR_ME_MOVE: &str = "BURN_BRIGHT_FOR_ME_MOVE";
const ENRAGE_MOVE: &str = "ENRAGE_MOVE";
const OFF_WITH_YOUR_HEAD_REPEAT: i32 = 5;
const OFF_WITH_YOUR_HEAD_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const EXECUTION_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 18, 15);
const BURN_BRIGHT_STRENGTH: AscValue = AscValue::new(Ascension::DeadlyEnemies, 1, 1);

hooks! { impl Hooks<CreatureId> for Queen {
    fn after_death(&self, cx: &mut Cx, me: CreatureId, creature: CreatureId, _was_removal_prevented: bool) -> R {
        if cx.creature(creature).monster_id() == Some(MonsterId::TorchHeadAmalgam) && cx.is_alive(me) {
            cx.monster_mut(me).state[HAS_AMALGAM_DIED] = 1;
            // if (NextMove == BurnBrightForMeState) SetMoveImmediate(EnragedState)
            let burn_bright = monster::graph_of(cx.g, me).index_of(BURN_BRIGHT_FOR_ME_MOVE);
            if cx.monster(me).next_move == burn_bright {
                monster::set_move_immediate_by_id(cx.g, me, ENRAGE_MOVE, false);
            }
        }
        // The `creature == Creature` branch only updates music and an animation track.
        Ok(())
    }
}}

fn has_amalgam_died(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[HAS_AMALGAM_DIED] != 0
}
fn amalgam_alive(g: &Game, me: CreatureId) -> bool {
    !has_amalgam_died(g, me)
}

impl MonsterBehavior for Queen {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let puppet_strings = b.mv("PUPPET_STRINGS_MOVE", puppet_strings_move, vec![Intent::CardDebuff]);
            let youre_mine = b.mv("YOU_ARE_MINE_MOVE", youre_mine_move, vec![Intent::Debuff]);
            let youre_mine_branch = b.conditional("YOURE_MINE_NOW_BRANCH");
            let burn_bright = b.mv(BURN_BRIGHT_FOR_ME_MOVE, burn_bright_for_me_move, vec![Intent::Buff, Intent::Defend]);
            let burn_bright_branch = b.conditional("BURN_BRIGHT_FOR_ME_BRANCH");
            let off_with_your_head =
                b.mv("OFF_WITH_YOUR_HEAD_MOVE", off_with_your_head_move, vec![Intent::MultiAttack(OFF_WITH_YOUR_HEAD_DAMAGE.into(), OFF_WITH_YOUR_HEAD_REPEAT.into())]);
            let execution = b.mv("EXECUTION_MOVE", execution_move, vec![Intent::SingleAttack(EXECUTION_DAMAGE.into())]);
            let enraged = b.mv(ENRAGE_MOVE, enrage_move, vec![Intent::Buff]);
            b.follow(puppet_strings, youre_mine);
            b.follow(youre_mine, youre_mine_branch);
            b.cond(youre_mine_branch, burn_bright, amalgam_alive);
            b.cond(youre_mine_branch, off_with_your_head, has_amalgam_died);
            b.follow(burn_bright, burn_bright_branch);
            b.cond(burn_bright_branch, burn_bright, amalgam_alive);
            b.cond(burn_bright_branch, off_with_your_head, has_amalgam_died);
            b.follow(off_with_your_head, execution);
            b.follow(execution, enraged);
            b.follow(enraged, off_with_your_head);
            b.initial(puppet_strings);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, _me: CreatureId) -> R {
        // Amalgam = CombatState.Enemies.First(c => c.Monster is TorchHeadAmalgam): throws without an amalgam.
        let _amalgam = cx
            .enemies()
            .into_iter()
            .find(|c| cx.creature(*c).monster_id() == Some(MonsterId::TorchHeadAmalgam))
            .expect("Sequence contains no matching element (Queen needs a TorchHeadAmalgam)");
        Ok(())
    }
}

fn puppet_strings_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::ChainsOfBindingPower, targets, Dec::from_i32(3), Some(me), None)?;
    Ok(())
}

fn youre_mine_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::from_i32(99), Some(me), None)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, Dec::from_i32(99), Some(me), None)?;
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, Dec::from_i32(99), Some(me), None)?;
    Ok(())
}

fn burn_bright_for_me_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    let strength_amount = cx.asc(BURN_BRIGHT_STRENGTH);
    // MP-OK: `GetTeammatesOf(Creature)` is the enemy side (the monster's teammates), not players.
    let source: Vec<CreatureId> = cx.teammates_of(me);
    for item in source.into_iter().filter(|teammate| *teammate != me) {
        PowerCmd::apply(cx, PowerId::StrengthPower, item, Dec::from_i32(strength_amount), Some(me), None)?;
    }
    CreatureCmd::gain_block(cx, me, Dec::from_i32(20), ValueProp::MOVE, None)?;
    Ok(())
}

fn off_with_your_head_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(OFF_WITH_YOUR_HEAD_DAMAGE), OFF_WITH_YOUR_HEAD_REPEAT)
}

fn execution_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(EXECUTION_DAMAGE))
}

fn enrage_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}
